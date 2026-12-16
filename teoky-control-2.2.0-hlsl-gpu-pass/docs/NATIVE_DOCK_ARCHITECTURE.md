# TEOKY Native Dock — architecture decision record

Status: proposed implementation baseline for Windows 11. This document supersedes the egui + screenshots + CPU readback experiment as the target architecture.

## Product definition

TEOKY is a lightweight native desktop dock / taskbar companion for Windows 11. It is not a Windows Widgets Board provider. Windows Widgets are hosted inside the system Widgets Board (Win+W) and are explicitly designed as glanceable cards, not desktop/taskbar replacements:
https://learn.microsoft.com/windows/apps/design/widgets/

The app has two surfaces:
- **Dock surface:** a compact, always-available native desktop bar.
- **Control Center:** a secondary, on-demand window for full task/project/finance editing.

The dock must not start as a conventional 430x680 application window.

## Architecture

### Window and shell integration
- Native Win32 HWND with explicit styles, DPI awareness, monitor selection, z-order, hit testing, and lifecycle handling.
- Register as an appbar using SHAppBarMessage (ABM_NEW / ABM_QUERYPOS / ABM_SETPOS / ABM_REMOVE) only if we choose to reserve work area. Appbar registration is not equivalent to replacing Explorer's taskbar: Windows deliberately positions the system taskbar outermost on a shared edge. See:
  https://learn.microsoft.com/en-us/windows/win32/shell/application-desktop-toolbars
- If the product requirement remains to visually replace/cover the stock taskbar, implement that as a separate compatibility mode with explicit Explorer/taskbar state detection, recovery on crash/restart, multi-monitor handling, fullscreen behavior, and a guaranteed restore path. Never hide the taskbar in an unguarded process startup call.
- Dock remains a normal user-mode process; no shell injection, Explorer patching, or undocumented taskbar hooks.

### Rendering
- One D3D11 device per process.
- DirectComposition target bound to the dock HWND.
- DXGI composition swap chain created with IDXGIFactory2::CreateSwapChainForComposition.
- DComp visual tree owns the swap chain and is committed with IDCompositionDevice::Commit.
- HLSL pixel shader renders the material directly into the swap-chain back buffer.
- No egui/OpenGL compositor in the dock rendering path.
- Keep a CPU-rendered fallback only for diagnostics, not as the main UI.

Microsoft references:
- DirectComposition overview: https://learn.microsoft.com/en-us/windows/win32/directcomp/directcomposition-portal
- DirectComposition initialization: https://learn.microsoft.com/en-us/windows/win32/directcomp/initialize-directcomposition
- Composition swap chain: https://learn.microsoft.com/en-us/windows/win32/api/dxgi1_2/nf-dxgi1_2-idxgifactory2-createswapchainforcomposition

### Background material / capture
- Do not use the screenshots crate, full-screen CPU bitmap copies, Rust Vec<u8> frame queues, D3D11 staging readback, or per-frame CPU->GPU uploads.
- Use Windows.Graphics.Capture with a D3D11 frame pool on the same D3D11 device where possible.
- Keep a bounded frame pool (initial target: 2 frames); process only the newest frame and release it immediately.
- Copy/crop the dock's underlying region on the GPU into a small material texture. Do not retain full-resolution desktop frames in application memory longer than required by the capture API.
- If direct GPU texture interop proves unreliable on supported hardware, use a documented shared-resource path and explicit synchronization. Prefer IDXGIResource1::CreateSharedHandle / NT handles over legacy GetSharedHandle where available.
- Capture must be disabled when the dock is hidden, in fullscreen, or when the material is not visible. Stop animations and release transient resources when idle.
- Exclude TEOKY's own HWND from capture to prevent feedback.

References:
- Windows Graphics Capture: https://learn.microsoft.com/en-us/windows/uwp/audio-video-camera/screen-capture
- Direct3D11CaptureFramePool: https://learn.microsoft.com/en-us/uwp/api/windows.graphics.capture.direct3d11captureframepool.create
- Shared texture guidance: https://learn.microsoft.com/en-us/windows/win32/api/dxgi/nf-dxgi-idxgiresource-getsharedhandle

## Resource budget and performance gates

Targets, to be measured on the user's Windows 11 machine rather than claimed from code:
- Idle CPU: near 0% average; no polling loop.
- Idle GPU: near 0% when there are no animations and no new capture frames.
- Visible dock: target 60 FPS on supported hardware; use frame pacing / composition present, not a busy loop.
- Capture: maximum 2 queued frames; latest-frame-wins.
- No per-frame full-screen CPU allocations or GPU readback.
- Memory: no WebView2/browser runtime in the dock; no full-resolution CPU desktop image. Report actual private working set and GPU dedicated/shared memory in test builds.
- On hidden/minimized/occluded state: stop capture and animation; release transient render targets where possible.

## Implementation phases

1. **Native shell spike:** Win32 HWND, DPI-aware placement, monitor-aware positioning, message loop, safe close/restore, tray/activation. No desktop capture yet.
2. **DirectComposition spike:** D3D11 device + composition swap chain + DirectComposition visual. Verify correct alpha, resize, device removal, DPI and multi-monitor behavior.
3. **Dock layout:** native GPU-rendered dock visuals and input hit testing. Keep data model/SQLite in Rust behind a narrow FFI boundary only if useful; do not make egui the dock surface.
4. **Capture spike:** WGC frame pool with bounded buffers, GPU-only crop to dock region, own-window exclusion, pause/resume.
5. **Liquid material:** HLSL blur/refraction/rim lighting, tune against Glass Dock reference screenshots.
6. **Taskbar integration:** appbar work-area mode first; optional taskbar-cover mode only after recovery and fullscreen behavior tests.
7. **Acceptance:** startup, idle resource usage, 60 FPS target, orientation, alt-tab, fullscreen games, Explorer restart, crash restore, DPI, multiple monitors.

## Explicitly rejected approaches

- eframe/egui as the permanent dock shell.
- screenshots crate polling at ~5 FPS.
- full-monitor RGBA Vec copied to CPU every frame.
- D3D11 render -> staging texture -> CPU readback -> OpenGL upload.
- hiding Shell_TrayWnd without recovery/monitor/fullscreen lifecycle handling.
- claiming D3D11 is the visible renderer merely because the shader compiles or a D3D11 device initializes.

## Existing project assets

The current HLSL shader and SQLite model can be treated as starting assets, not proof of a functioning native composition pipeline. The old D3D11 bridge currently uploads CPU pixels, renders to a shared texture, then reads it back through a staging texture; that entire readback path is specifically excluded from the target design.
