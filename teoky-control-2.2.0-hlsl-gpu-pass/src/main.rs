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

#[cfg(target_os = "windows")]
struct TaskbarGuard { hwnd: *mut std::ffi::c_void }

#[cfg(target_os = "windows")]
impl TaskbarGuard {
    fn hide() -> Self {
        use std::ffi::c_void;
        #[link(name = "user32")]
        extern "system" {
            fn FindWindowW(class_name: *const u16, window_name: *const u16) -> *mut c_void;
            fn ShowWindow(hwnd: *mut c_void, command: i32) -> i32;
        }
        let class: Vec<u16> = "Shell_TrayWnd".encode_utf16().chain(Some(0)).collect();
        let hwnd = unsafe { FindWindowW(class.as_ptr(), std::ptr::null()) };
        if !hwnd.is_null() { unsafe { ShowWindow(hwnd, 0); } }
        Self { hwnd }
    }
}

#[cfg(target_os = "windows")]
impl Drop for TaskbarGuard {
    fn drop(&mut self) {
        #[link(name = "user32")]
        extern "system" { fn ShowWindow(hwnd: *mut std::ffi::c_void, command: i32) -> i32; }
        if !self.hwnd.is_null() { unsafe { ShowWindow(self.hwnd, 5); } }
    }
}

#[cfg(target_os = "windows")]
fn screen_size() -> (f32, f32) {
    #[link(name = "user32")]
    extern "system" { fn GetSystemMetrics(index: i32) -> i32; }
    unsafe { (GetSystemMetrics(0) as f32, GetSystemMetrics(1) as f32) }
}

fn main() -> eframe::Result<()> {
    #[cfg(target_os = "windows")]
    let _taskbar_guard = TaskbarGuard::hide();

    #[cfg(target_os = "windows")]
    let (screen_w, screen_h) = screen_size();
    #[cfg(not(target_os = "windows"))]
    let (screen_w, screen_h) = (1440.0_f32, 900.0_f32);

    let dock_w = screen_w.min(1040.0);
    let dock_h = 104.0;
    let x = (screen_w - dock_w) * 0.5;
    let y = screen_h - dock_h;

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([dock_w, dock_h])
            .with_min_inner_size([dock_w, dock_h])
            .with_position([x, y])
            .with_title("TEOKY Dock")
            .with_resizable(false)
            .with_decorations(false)
            .with_transparent(true)
            .with_always_on_top()
            .with_taskbar(false),
        ..Default::default()
    };

    eframe::run_native(
        "TEOKY Dock",
        options,
        Box::new(|cc| Ok(Box::new(TeokyApp::new(cc)))),
    )
}
