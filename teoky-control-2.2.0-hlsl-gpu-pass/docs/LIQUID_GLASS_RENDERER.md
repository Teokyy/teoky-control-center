# TEOKY Liquid Glass renderer — staged integration

This release adds the first material shader asset and typed parameter model:

- curved UV displacement (refraction)
- multi-tap scene blur
- graphite tint
- Fresnel-like rim highlight
- subtle animated specular glint

## Important implementation boundary

The Windows app now has an **opt-in desktop scene capture path** using the `screenshots` crate. It is disabled by default, marks the TEOKY window as excluded from capture (`WDA_EXCLUDEFROMCAPTURE`), keeps only a one-frame in-memory queue, and never writes or transmits frames. The live captured monitor image is used as a backdrop behind the transparent egui window.

The HLSL shader is still **not executed by the application**: eframe uses the `glow` backend and the captured image is not yet bound as a shader input. The current milestone proves the live scene source and privacy gate, not pixel-accurate liquid refraction.

## Next engineering steps

1. Replace the monitor screenshot backend with Windows Graphics Capture + a D3D11 device for lower latency and region capture.
2. Share/copy the captured frame into a D3D11 texture owned by the renderer.
3. Move egui from `glow` to a custom `wgpu`/D3D11-compatible render path or add a native D3D11 composition surface.
4. Compile `shaders/liquid_glass.hlsl` and bind the live scene texture as shader input.
5. Add resize, occlusion, display-change, HDR, multi-monitor, and capture-permission handling.
6. Test on Windows 11 hardware and verify GPU/CPU fallback behavior.

The current version is a shader + parameter foundation, not a claim of feature parity with Glass Dock yet.


## 2.2.1 visual calibration

The supplied Glass Dock 2.0.1 screenshots show a dark material, 50% liquid effect, 50% blur, and disabled glass icons. The active egui_glow shader has been tuned toward the visible material characteristics: graphite tint, rounded bright edge, soft perimeter glow, broad horizontal reflection, and restrained chromatic separation. The screenshot's 50% sliders are UI values, not known physical shader coefficients; the current starting mapping is 0.50 refraction and a 4 px blur radius, and remains an artistic calibration.

**Rendering status:** the OpenGL callback in `src/liquid_glass_renderer.rs` is the path currently composited into the egui UI. `src/native_d3d11.rs` and `native/d3d11_bridge.cpp` create and render to a D3D11 shared texture, but that texture is not yet imported into the egui compositor. The D3D11 path must not be described as the visible UI renderer until that interop step is implemented and tested on Windows.
