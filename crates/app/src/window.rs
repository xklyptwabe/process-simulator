use std::time::{Duration, Instant};

use eframe::egui;
use process_simulator_core::{CatalogStore, KnownGame, SessionId, Simulator};

const REPAINT_INTERVAL: Duration = Duration::from_millis(500);
const HIGHLIGHT_DURATION: Duration = Duration::from_secs(2);
const MATCHES_HEIGHT: f32 = 200.0;

pub struct Window {
    simulator: Simulator,
    catalog: CatalogStore,
    query: String,
    matches: Vec<KnownGame>,
    rewind_matches: bool,
    selected: Option<KnownGame>,
    executable: String,
    highlighted: Option<(SessionId, Instant)>,
    reveal_highlighted: bool,
    error: Option<String>,
}

impl Window {
    pub fn new(simulator: Simulator, catalog: CatalogStore) -> Self {
        let error = simulator.clean_up_leftovers().err().map(|e| e.to_string());
        Self {
            simulator,
            catalog,
            query: String::new(),
            matches: Vec::new(),
            rewind_matches: false,
            selected: None,
            executable: String::new(),
            highlighted: None,
            reveal_highlighted: false,
            error,
        }
    }

    fn update_matches(&mut self) {
        self.matches = if self.query.is_empty() || self.selected.is_some() {
            Vec::new()
        } else {
            let found = self.catalog.catalog().search(&self.query);
            found.into_iter().cloned().collect()
        };
    }

    fn select(&mut self, game: KnownGame) {
        self.query = game.name().to_owned();
        self.executable = game.executable().to_owned();
        self.selected = Some(game);
        self.matches.clear();
    }

    fn start(&mut self) {
        let Some(game) = &self.selected else { return };
        let Some(game) = game.with_executable(&self.executable) else {
            return;
        };
        let active = self.simulator.sessions();
        match self.simulator.start_session(&game) {
            Ok(id) => {
                self.error = None;
                if active.iter().any(|s| s.id == id) {
                    self.highlighted = Some((id, Instant::now()));
                    self.reveal_highlighted = true;
                }
            }
            Err(e) => self.error = Some(e.to_string()),
        }
    }

    fn search_field(&mut self, ui: &mut egui::Ui) {
        let field = egui::TextEdit::singleline(&mut self.query)
            .hint_text("Search games")
            .desired_width(f32::INFINITY);
        if ui.add(field).changed() {
            self.selected = None;
            self.update_matches();
            self.rewind_matches = true;
        }
    }

    fn match_list(&mut self, ui: &mut egui::Ui) {
        if self.matches.is_empty() {
            return;
        }
        let row_height = ui.spacing().interact_size.y;
        let mut picked = None;
        let mut list = egui::ScrollArea::vertical()
            .id_salt("matches")
            .max_height(MATCHES_HEIGHT)
            .auto_shrink([false, true]);
        if std::mem::take(&mut self.rewind_matches) {
            list = list.vertical_scroll_offset(0.0);
        }
        list.show_rows(ui, row_height, self.matches.len(), |ui, rows| {
            for game in &self.matches[rows] {
                let row = egui::Button::selectable(false, game.name()).truncate();
                if ui.add(row).clicked() {
                    picked = Some(game.clone());
                }
            }
        });
        if let Some(game) = picked {
            self.select(game);
        }
    }

    fn start_controls(&mut self, ui: &mut egui::Ui) {
        if let Some(game) = &self.selected {
            if !game.alternatives().is_empty() {
                egui::ComboBox::from_id_salt("executable")
                    .selected_text(self.executable.as_str())
                    .truncate()
                    .show_ui(ui, |ui| {
                        for executable in game.executables() {
                            let checked = self.executable == *executable;
                            if ui.selectable_label(checked, executable).clicked() {
                                self.executable = executable.clone();
                            }
                        }
                    });
            }
        }
        let start = egui::Button::new("Start");
        if ui.add_enabled(self.selected.is_some(), start).clicked() {
            self.start();
        }
    }

    fn session_list(&mut self, ui: &mut egui::Ui) {
        let highlighted = self
            .highlighted
            .filter(|(_, since)| since.elapsed() < HIGHLIGHT_DURATION)
            .map(|(id, _)| id);
        let sessions = self.simulator.sessions();
        let mut stopped = None;
        let mut reveal = std::mem::take(&mut self.reveal_highlighted);
        egui::ScrollArea::vertical()
            .id_salt("sessions")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for session in sessions {
                    let mut frame = egui::Frame::new().inner_margin(4);
                    if highlighted == Some(session.id) {
                        frame = frame.fill(ui.visuals().selection.bg_fill);
                    }
                    let row = frame.show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let layout = egui::Layout::right_to_left(egui::Align::Center);
                            ui.with_layout(layout, |ui| {
                                if ui.button("Stop").clicked() {
                                    stopped = Some(session.id);
                                }
                                ui.monospace(clock(session.elapsed));
                                let layout = egui::Layout::left_to_right(egui::Align::Center);
                                ui.with_layout(layout, |ui| {
                                    ui.add(egui::Label::new(&session.game_name).truncate());
                                });
                            });
                        });
                    });
                    if highlighted == Some(session.id) && std::mem::take(&mut reveal) {
                        row.response.scroll_to_me(None);
                    }
                }
            });
        if let Some(id) = stopped {
            self.error = self.simulator.stop_session(id).err().map(|e| e.to_string());
        }
    }
}

impl eframe::App for Window {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let refreshing = self.catalog.is_refreshing();
        self.catalog.poll();
        if refreshing && !self.catalog.is_refreshing() {
            self.update_matches();
        }

        egui::CentralPanel::default().show(ui, |ui| {
            self.search_field(ui);
            self.match_list(ui);
            self.start_controls(ui);
            if let Some(error) = &self.error {
                ui.colored_label(ui.visuals().error_fg_color, error);
            }
            ui.separator();
            self.session_list(ui);
        });

        ui.ctx().request_repaint_after(REPAINT_INTERVAL);
    }
}

fn clock(elapsed: Duration) -> String {
    let seconds = elapsed.as_secs();
    format!(
        "{}:{:02}:{:02}",
        seconds / 3600,
        seconds / 60 % 60,
        seconds % 60
    )
}
