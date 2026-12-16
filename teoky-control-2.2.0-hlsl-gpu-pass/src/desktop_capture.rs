//! Opt-in local desktop scene capture for the Liquid Glass background.
//! Frames stay in process memory and are never written to disk or transmitted.
//! The TEOKY window is excluded from Windows capture to prevent feedback loops.

use std::{sync::{mpsc::{self, Receiver}, Arc, atomic::{AtomicBool, Ordering}}, thread, time::Duration};

#[derive(Clone)]
pub struct DesktopFrame {
    pub width: usize,
    pub height: usize,
    pub rgba: Vec<u8>,
    /// UV rectangle corresponding to the TEOKY window inside the captured monitor.
    pub uv_min: [f32; 2],
    pub uv_max: [f32; 2],
    /// True when rgba already contains the D3D11-processed material output.
    pub d3d11_processed: bool,
}

pub struct DesktopCapture {
    rx: Receiver<DesktopFrame>,
    enabled: Arc<AtomicBool>,
}

impl DesktopCapture {
    pub fn start() -> Self {
        let (tx, rx) = mpsc::sync_channel(1);
        let enabled = Arc::new(AtomicBool::new(false));
        let worker_enabled = Arc::clone(&enabled);
        thread::Builder::new().name("teoky-desktop-scene".into()).spawn(move || {
            loop {
                if worker_enabled.load(Ordering::Acquire) {
                    if let Some(frame) = capture_once() {
                        // Keep only the newest frame; never queue old desktop images.
                        let _ = tx.try_send(frame);
                    }
                    thread::sleep(Duration::from_millis(180));
                } else {
                    thread::sleep(Duration::from_millis(250));
                }
            }
        }).expect("failed to start desktop capture worker");
        Self { rx, enabled }
    }

    pub fn set_enabled(&self, value: bool) {
        self.enabled.store(value, Ordering::Release);
    }

    pub fn try_recv(&self) -> Result<DesktopFrame, std::sync::mpsc::TryRecvError> {
        self.rx.try_recv()
    }
}

fn capture_once() -> Option<DesktopFrame> {
    use screenshots::Screen;
    use std::ffi::c_void;

    #[repr(C)]
    struct Rect { left: i32, top: i32, right: i32, bottom: i32 }
    type Hwnd = *mut c_void;
    #[link(name = "user32")]
    extern "system" {
        fn FindWindowW(class_name: *const u16, window_name: *const u16) -> Hwnd;
        fn GetWindowRect(hwnd: Hwnd, rect: *mut Rect) -> i32;
        fn SetWindowDisplayAffinity(hwnd: Hwnd, affinity: u32) -> i32;
    }

    let title: Vec<u16> = "TEOKY Control Center".encode_utf16().chain(Some(0)).collect();
    let hwnd = unsafe { FindWindowW(std::ptr::null(), title.as_ptr()) };
    if hwnd.is_null() { return None; }
    // WDA_EXCLUDEFROMCAPTURE: prevent capturing our own window into its background.
    let _ = unsafe { SetWindowDisplayAffinity(hwnd, 0x00000011) };
    let mut rect = Rect { left: 0, top: 0, right: 0, bottom: 0 };
    if unsafe { GetWindowRect(hwnd, &mut rect) } == 0 { return None; }

    let screens = Screen::all().ok()?;
    let screen = screens.into_iter().find(|s| {
        let d = s.display_info;
        rect.left >= d.x && rect.top >= d.y && rect.left < d.x + d.width as i32 && rect.top < d.y + d.height as i32
    })?;
    let info = screen.display_info;
    let image = screen.capture().ok()?;
    let width = image.width() as usize;
    let height = image.height() as usize;
    if width == 0 || height == 0 { return None; }

    let sx = info.width as f32 / width as f32;
    let sy = info.height as f32 / height as f32;
    let left = ((rect.left - info.x) as f32 / sx).clamp(0.0, width as f32);
    let top = ((rect.top - info.y) as f32 / sy).clamp(0.0, height as f32);
    let right = ((rect.right - info.x) as f32 / sx).clamp(0.0, width as f32);
    let bottom = ((rect.bottom - info.y) as f32 / sy).clamp(0.0, height as f32);

    Some(DesktopFrame {
        width,
        height,
        rgba: image.into_raw(),
        uv_min: [left / width as f32, top / height as f32],
        uv_max: [right / width as f32, bottom / height as f32],
        d3d11_processed: false,
    })
}
