//! Minimal native D3D11 bootstrap. It creates a hardware device and compiles
//! the TEOKY HLSL pixel shader. Presentation/composition is a later milestone.
use std::{ffi::{c_char, CStr}, ptr};

#[repr(C)]
struct NativeState { _private: [u8; 0] }

#[cfg(target_os = "windows")]
#[link(name = "teoky_d3d11_bridge", kind = "static")]
extern "C" {
    fn teoky_d3d11_create(source: *const c_char, len: usize, out: *mut *mut NativeState,
                          error: *mut c_char, error_cap: usize) -> i32;
    fn teoky_d3d11_destroy(state: *mut NativeState);
    fn teoky_d3d11_create_shared_surface(state: *mut NativeState, width: u32, height: u32,
        handle: *mut *mut std::ffi::c_void, error: *mut c_char, error_cap: usize) -> i32;
    fn teoky_d3d11_clear_shared_surface(state: *mut NativeState, r: f32, g: f32, b: f32, a: f32) -> i32;
    fn teoky_d3d11_readback(state: *mut NativeState, output: *mut u8, output_len: usize, error: *mut c_char, error_cap: usize) -> i32;
    fn teoky_d3d11_render_scene(state: *mut NativeState, pixels: *const u8, width: u32, height: u32,
        lens: f32, radius: f32, lod: f32, bezier: f32, brightness: f32, saturation: f32,
        chroma: f32, veil: f32, specular: f32, shadow: f32, bulge: f32,
        error: *mut c_char, error_cap: usize) -> i32;
}

pub struct NativeD3D11 {
    #[cfg(target_os = "windows")]
    state: *mut NativeState,
}

impl NativeD3D11 {
    #[cfg(target_os = "windows")]
    pub fn initialize() -> Result<Self, String> {
        let source = include_bytes!("../shaders/d3d11_liquid_glass.hlsl");
        let mut state = ptr::null_mut();
        let mut error = [0i8; 512];
        let hr = unsafe {
            teoky_d3d11_create(source.as_ptr().cast(), source.len(), &mut state,
                               error.as_mut_ptr(), error.len())
        };
        if hr < 0 || state.is_null() {
            let message = unsafe { CStr::from_ptr(error.as_ptr()) }.to_string_lossy().into_owned();
            return Err(if message.is_empty() { format!("D3D11 initialization failed: HRESULT 0x{:08X}", hr as u32) } else { message });
        }
        Ok(Self { state })
    }

    #[cfg(not(target_os = "windows"))]
    pub fn initialize() -> Result<Self, String> { Err("Native D3D11 is available only on Windows".into()) }

    /// Executes the HLSL material on the latest CPU-captured scene and writes the result
    /// into the shared D3D11 render target. The output is GPU-resident after upload.
    #[cfg(target_os = "windows")]
    pub fn render_scene(&mut self, pixels: &[u8], width: u32, height: u32, values: [f32; 11]) -> Result<(), String> {
        if pixels.len() != width as usize * height as usize * 4 { return Err("Invalid scene buffer size".into()); }
        let mut error = [0i8; 512];
        let hr = unsafe { teoky_d3d11_render_scene(self.state, pixels.as_ptr(), width, height,
            values[0], values[1], values[2], values[3], values[4], values[5], values[6],
            values[7], values[8], values[9], values[10], error.as_mut_ptr(), error.len()) };
        if hr < 0 {
            let message = unsafe { CStr::from_ptr(error.as_ptr()) }.to_string_lossy().into_owned();
            Err(if message.is_empty() { format!("D3D11 render failed: HRESULT 0x{:08X}", hr as u32) } else { message })
        } else { Ok(()) }
    }

    /// Allocates a BGRA8 render target shareable with another D3D device/API.
    /// The returned HANDLE is valid only while this renderer remains alive.
    #[cfg(target_os = "windows")]
    pub fn create_shared_surface(&mut self, width: u32, height: u32) -> Result<*mut std::ffi::c_void, String> {
        let mut handle = ptr::null_mut();
        let mut error = [0i8; 512];
        let hr = unsafe { teoky_d3d11_create_shared_surface(self.state, width, height,
            &mut handle, error.as_mut_ptr(), error.len()) };
        if hr < 0 || handle.is_null() {
            let message = unsafe { CStr::from_ptr(error.as_ptr()) }.to_string_lossy().into_owned();
            return Err(if message.is_empty() { format!("Shared D3D11 surface failed: HRESULT 0x{:08X}", hr as u32) } else { message });
        }
        Ok(handle)
    }

    #[cfg(target_os = "windows")]
    pub fn readback_rgba(&mut self, width: u32, height: u32) -> Result<Vec<u8>, String> {
        let mut pixels = vec![0u8; width as usize * height as usize * 4];
        let mut error = [0i8; 512];
        let hr = unsafe { teoky_d3d11_readback(self.state, pixels.as_mut_ptr(), pixels.len(), error.as_mut_ptr(), error.len()) };
        if hr < 0 {
            let message = unsafe { CStr::from_ptr(error.as_ptr()) }.to_string_lossy().into_owned();
            Err(if message.is_empty() { format!("D3D11 readback failed: HRESULT 0x{:08X}", hr as u32) } else { message })
        } else { Ok(pixels) }
    }

    #[cfg(target_os = "windows")]
    pub fn clear_shared_surface(&mut self, color: [f32; 4]) -> Result<(), String> {
        let hr = unsafe { teoky_d3d11_clear_shared_surface(self.state, color[0], color[1], color[2], color[3]) };
        if hr < 0 { Err(format!("D3D11 surface clear failed: HRESULT 0x{:08X}", hr as u32)) } else { Ok(()) }
    }
}

#[cfg(target_os = "windows")]
impl Drop for NativeD3D11 {
    fn drop(&mut self) { unsafe { teoky_d3d11_destroy(self.state) }; }
}

