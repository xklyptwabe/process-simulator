use std::time::{Duration, Instant};

use eframe::egui;
use process_simulator_core::{CatalogStore, KnownGame, SessionId, SessionInfo, Simulator};

const REPAINT_INTERVAL: Duration = Duration::from_millis(500);
const HIGHLIGHT_DURATION: Duration = Duration::from_secs(2);
const MATCHES_HEIGHT: f32 = 200.0;
const START_WIDTH: f32 = 72.0;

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

    fn has_active_query(&self) -> bool {
        self.selected.is_none() && !self.query.is_empty()
    }

    fn update_matches(&mut self) {
        self.matches = if self.has_active_query() {
            let found = self.catalog.catalog().search(&self.query);
            found.into_iter().cloned().collect()
        } else {
            Vec::new()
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
        match self.simulator.start_session_with_status(&game) {
            Ok(start) => {
                self.error = None;
                self.highlighted = start.already_running.then(|| (start.id, Instant::now()));
                self.reveal_highlighted = start.already_running;
            }
            Err(e) => self.error = Some(e.to_string()),
        }
    }

    fn search_field(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            let start = egui::Button::new("Start").min_size(egui::vec2(START_WIDTH, 26.0));
            let field = egui::TextEdit::singleline(&mut self.query)
                .hint_text("Search games")
                .desired_width(ui.available_width() - START_WIDTH - ui.spacing().item_spacing.x);
            if ui.add(field).changed() {
                self.selected = None;
                self.update_matches();
                self.rewind_matches = true;
            }
            if ui.add_enabled(self.selected.is_some(), start).clicked() {
                self.start();
            }
        });
    }

    fn match_list(&mut self, ui: &mut egui::Ui) {
        if self.matches.is_empty() {
            if self.has_active_query() {
                ui.weak("No matching games");
            }
            return;
        }
        let row_height = ui.spacing().interact_size.y;
        let mut picked = None;
        let mut list = egui::ScrollArea::vertical()
            .id_salt("matches")
            .max_height(MATCHES_HEIGHT.min(ui.available_height() / 2.0))
            .auto_shrink([false, true]);
        if std::mem::take(&mut self.rewind_matches) {
            list = list.vertical_scroll_offset(0.0);
        }
        list.show_rows(ui, row_height, self.matches.len(), |ui, rows| {
            for game in &self.matches[rows] {
                let row = egui::Button::selectable(false, game.name())
                    .min_size(egui::vec2(ui.available_width(), row_height))
                    .truncate();
                if ui
                    .add(row)
                    .on_hover_text(game.executables().join("\n"))
                    .clicked()
                {
                    picked = Some(game.clone());
                }
            }
        });
        if let Some(game) = picked {
            self.select(game);
        }
    }

    fn executable_picker(&mut self, ui: &mut egui::Ui) {
        let Some(game) = &self.selected else { return };
        if game.alternatives().is_empty() {
            ui.add(egui::Label::new(game.executable()).truncate());
            return;
        }
        egui::ComboBox::from_id_salt("executable")
            .width(ui.available_width())
            .selected_text(self.executable.as_str())
            .truncate()
            .show_ui(ui, |ui| {
                for executable in game.executables() {
                    let checked = self.executable == *executable;
                    if ui.selectable_label(checked, executable).clicked() {
                        self.executable = executable.clone();
                    }
                }
            })
            .response
            .on_hover_text(&self.executable);
    }

    fn session_list(&mut self, ui: &mut egui::Ui, sessions: &[SessionInfo]) {
        let highlighted = self
            .highlighted
            .filter(|(_, since)| since.elapsed() < HIGHLIGHT_DURATION)
            .map(|(id, _)| id);
        ui.heading("Active sessions");
        if sessions.is_empty() {
            ui.weak("No active sessions");
            return;
        }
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
            ui.spacing_mut().item_spacing.y = 6.0;
            ui.heading("New session");
            self.search_field(ui);
            self.match_list(ui);
            self.executable_picker(ui);
            if let Some(error) = &self.error {
                ui.colored_label(ui.visuals().error_fg_color, error);
            }
            ui.separator();
            let sessions = self.simulator.sessions();
            self.session_list(ui, &sessions);
            if !sessions.is_empty() || self.catalog.is_refreshing() {
                ui.ctx().request_repaint_after(REPAINT_INTERVAL);
            }
        });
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
