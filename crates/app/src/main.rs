#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod window;

use std::process::ExitCode;

use process_simulator_core::{CatalogStore, HttpFetcher, Language, SettingsStore, Simulator};

fn startup_error(title: &str, message: &str) -> ExitCode {
    rfd::MessageDialog::new()
        .set_title(title)
        .set_level(rfd::MessageLevel::Error)
        .set_description(message)
        .show();
    ExitCode::FAILURE
}

fn main() -> ExitCode {
    let Ok(settings) = SettingsStore::for_current_user() else {
        let text = Language::system().messages();
        return startup_error(text.title, text.missing_app_folders);
    };
    let language = settings.language().unwrap_or_else(|_| Language::system());
    let text = language.messages();
    let simulator = Simulator::new(settings);
    let Ok(catalog) = CatalogStore::for_current_user(HttpFetcher) else {
        return startup_error(text.title, text.missing_app_folders);
    };
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([440.0, 520.0])
            .with_min_inner_size([320.0, 340.0]),
        ..Default::default()
    };
    match eframe::run_native(
        text.title,
        options,
        Box::new(|_| Ok(Box::new(window::Window::new(simulator, catalog, language)))),
    ) {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => startup_error(text.title, text.window_failed),
    }
}
