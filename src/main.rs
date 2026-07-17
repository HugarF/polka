#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod api;
mod app;
mod http;
mod model;
mod score;
mod storage;
mod ui;

use app::PolkaApp;
use eframe::egui;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1100.0, 720.0])
            .with_min_inner_size([720.0, 480.0])
            .with_title("Polka"),
        ..Default::default()
    };

    eframe::run_native(
        "Polka",
        options,
        Box::new(|cc| Ok(Box::new(PolkaApp::new(cc)))),
    )
}
