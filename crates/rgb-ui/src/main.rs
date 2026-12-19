#![cfg_attr(windows, windows_subsystem = "windows")]

mod api;
mod app;
mod i18n;
mod rig_preview;
mod theme;

use crate::app::{RgbUiApp, UI_VERSION};
use crate::theme::load_app_icon_data;
use eframe::egui;

fn main() -> eframe::Result<()> {
    let mut viewport = egui::ViewportBuilder::default()
        .with_title(format!("rgb4all {UI_VERSION} — Native RGB Controller"))
        .with_inner_size([1160.0, 820.0])
        .with_min_inner_size([640.0, 560.0]);

    if let Some(icon) = load_app_icon_data() {
        viewport = viewport.with_icon(std::sync::Arc::new(icon));
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "rgb4all",
        options,
        Box::new(|cc| Ok(Box::new(RgbUiApp::new(cc)))),
    )
}
