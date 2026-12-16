# TEOKY Control Center 1.4.0

Windows desktop productivity app built with Rust, eframe/egui and SQLite.

## Features
- Tasks with priority, project, deadlines and completion state.
- Projects.
- Finance journal and recurring payments.
- Local SQLite storage.
- Windows notifications for due tasks.
- Native Windows DWM Acrylic backdrop and Glass UI surfaces.
- Opt-in live desktop scene capture, kept in memory and excluded from network/storage.
- Captured desktop scene can be shown behind the translucent TEOKY UI; disabled by default.
- HLSL refraction shader remains a prototype and is not yet executed by egui/glow.

## Privacy controls

- Desktop capture is disabled by default.
- It starts only after the user presses `Стекло: ВКЛ` in the app header.
- The TEOKY window is marked `WDA_EXCLUDEFROMCAPTURE` to avoid feedback loops.
- Frames remain in RAM, with a one-frame queue; no screenshot files are created and no frame is sent over the network.
- Press `Стекло: ВЫКЛ` to stop capture and clear the displayed frame.

## Build

Install the Rust stable toolchain, then run:

```powershell
cargo fmt --check
cargo test
cargo build --release
```

## Desktop scene capture and Liquid Glass status

On Windows, the header has a `Стекло: ВКЛ/ВЫКЛ` switch. Capture is **off by default** and starts only after the user enables it. The app marks its own window with `WDA_EXCLUDEFROMCAPTURE` to avoid recursive capture. Frames are held in memory only, with a one-frame queue, and are not written or transmitted. Turning the switch off stops new captures and clears the displayed texture.

This milestone connects a live desktop scene behind the transparent window, but it does not yet execute the HLSL refraction shader. The visual is a live captured backdrop blended with the glass UI, not full Glass Dock parity.

## Liquid Glass status

`shaders/liquid_glass.hlsl` contains a first-pass material shader for refraction, blur, tint and edge highlights. It expects a scene texture from a Windows Graphics Capture + D3D11 component. That capture/renderer bridge is not included in this milestone; the app continues to use DWM Acrylic. See `docs/LIQUID_GLASS_RENDERER.md`.

All task and finance data remains in the local SQLite database. This release adds no telemetry or network features and does not capture the screen.

## 1.5.0 GLSL material stage
A GLSL 330 core translation of the liquid-glass material is available in `shaders/gl/`.
See `docs/GLSL_MATERIAL.md` for uniforms and integration status. The shaders are not yet executed by the app.

## Live Liquid Glass renderer (1.6.0)

On Windows, enabling **Стекло** starts the opt-in desktop capture worker. The latest frame is passed to a persistent `egui_glow` OpenGL callback, uploaded to one reusable GPU texture, and rendered through `shaders/gl/liquid_glass.vert` and `shaders/gl/liquid_glass.frag`. The current material applies curved UV displacement, multi-tap blur, a cool tint, a rim highlight, and an animated glint.

Capture remains disabled by default. Frames are held in process memory and uploaded to the local GPU only; the app has no telemetry or network upload path for captured frames. Turning the effect off stops new captures and clears the retained scene frame. The renderer is Windows-only because it consumes the Windows desktop-capture module.

The renderer is now connected in source, but this archive has **not** been compiled or run on Windows in this environment. Actual visual quality, driver compatibility, and performance still require a Windows 11 test run. The current implementation uses CPU desktop capture and uploads frames to OpenGL; it is not yet a zero-copy Direct3D 11 / Windows Graphics Capture pipeline.


## 1.9.0 material controls

The Windows UI exposes live material controls for refraction, blur, tint, edge highlight and optical curvature. The GLSL fragment shader now clips the rendered material to an antialiased rounded rectangle. Captured frames are shared by reference between the UI and renderer to avoid cloning the full pixel buffer on each paint.

**Scope note:** this release still renders a single rounded glass surface across the app window. It does not yet create independent refractive surfaces for every card. Desktop capture still uses the CPU-side `screenshots` path; a native Windows Graphics Capture/D3D11-to-OpenGL interop path is not implemented.


## 1.9.0 material parity

This release adds expanded material controls and an independent D3D11 HLSL prototype. The active renderer remains the existing egui_glow/OpenGL path; the HLSL prototype is not yet connected to the application. See `docs/MATERIAL_PARITY_1_9.md` for exact status.

## 2.1.0 — Native D3D11 bootstrap

On Windows, startup now creates a hardware Direct3D 11 device and immediate context, compiles `VSMain` and `PSMain` from `shaders/d3d11_liquid_glass.hlsl` with `D3DCompile`, and creates vertex- and pixel-shader objects. The header status reports whether this initialization succeeded. The native COM objects are released when the app exits.

This milestone does **not** yet present through D3D11: the app still uses eframe/egui_glow for its window and the current opt-in desktop capture still uses the previous CPU capture path. Windows Graphics Capture, shared GPU textures, a D3D11 composition surface, and drawing independent glass panels remain the next integration tasks.

Windows builds compile `native/d3d11_bridge.cpp` through the `cc` build dependency and link `d3d11` and `d3dcompiler`.

### Windows build prerequisites for 2.1.0

- Rust stable toolchain (`rustup`, `cargo`).
- MSVC C++ Build Tools and a Windows 10/11 SDK, because the native bridge is compiled from C++ against the Windows graphics headers.
- A D3D11-capable graphics adapter/driver. If hardware device creation or HLSL compilation fails, the app continues to start on its existing egui_glow path and shows the D3D11 failure reason in the header tooltip.


## 2.1.0 — Shared D3D11 GPU surface foundation

The native D3D11 bridge can now allocate a BGRA8 texture with render-target and shader-resource bindings, expose its legacy DXGI shared handle, and clear the render target. This is a GPU-side surface allocation milestone, not yet a visible compositor: the existing egui_glow window does not consume this handle, Windows Graphics Capture is not wired into the D3D11 device, and the HLSL shader is still compiled but not drawn. The shared HANDLE is process/device-lifetime scoped and must not be persisted.

## 2.2.0 native material pass
The Windows D3D11 bridge now uploads the opt-in captured scene to a GPU texture, binds the compiled HLSL vertex/pixel shaders, updates the material constant buffer, and renders a full-screen pass into a shared BGRA8 render target. The output texture is not yet presented by the visible egui window. Capture still uses the existing CPU `screenshots` backend; Windows Graphics Capture is a later replacement. No frames are saved or transmitted.


## D3D11 material presentation (2.2.1)

On Windows, the native HLSL renderer now feeds its rendered BGRA8 surface back through a staging readback into the existing egui_glow presentation callback. The OpenGL callback uses a presentation-only path for D3D11-processed frames, retaining the rounded panel clip while avoiding a second application of the liquid-glass shader. This is an interoperability bridge, not zero-copy GPU sharing; a future WGL/DXGI shared-resource interop path can remove the CPU readback.
