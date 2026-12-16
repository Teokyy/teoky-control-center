use eframe::egui;
mod app;
mod db;
mod model;
mod glass;
#[cfg(target_os = "windows")]
mod desktop_capture;
#[cfg(target_os = "windows")]
mod liquid_glass_renderer;
#[cfg(target_os = "windows")]
mod native_d3d11;

use app::TeokyApp;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([430.0, 680.0])
            .with_min_inner_size([360.0, 500.0])
            .with_title("TEOKY Control Center")
            .with_resizable(true)
            .with_transparent(true),
            // Standard Windows window: no always-on-top behavior. Taskbar pinning is native.
        ..Default::default()
    };

    eframe::run_native(
        "TEOKY Control Center",
        options,
        Box::new(|cc| Ok(Box::new(TeokyApp::new(cc)))),
    )
}
