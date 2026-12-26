#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod window;

use process_simulator_core::{CatalogStore, HttpFetcher, SettingsStore, Simulator};

const TITLE: &str = "Process Simulator";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let simulator = Simulator::new(SettingsStore::for_current_user()?);
    let catalog = CatalogStore::for_current_user(HttpFetcher)?;
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([440.0, 520.0])
            .with_min_inner_size([320.0, 340.0]),
        ..Default::default()
    };
    eframe::run_native(
        TITLE,
        options,
        Box::new(|_| Ok(Box::new(window::Window::new(simulator, catalog)))),
    )?;
    Ok(())
}
