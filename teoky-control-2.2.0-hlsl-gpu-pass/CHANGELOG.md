# Changelog

## 2.2.1 — D3D11 presentation bridge
- Connected the HLSL D3D11 render target to the visible egui_glow scene path through an explicit staging readback.
- Added BGRA-to-RGBA conversion and a presentation bypass so the OpenGL compositor clips the D3D11 result to the rounded app surface without applying the liquid material twice.
- Added runtime status for successful HLSL output presentation and readback failures.


## 2.2.1 — Glass Dock visual calibration
- Tuned the live OpenGL liquid-glass material against the supplied Glass Dock 2.0.1 screenshots.
- Added a narrow rounded-rectangle edge rim, soft perimeter glow, broad horizontal reflection band, and restrained chromatic separation.
- Changed the live material tint from cool pale blue to dark graphite.
- Set the initial refraction control to 50%; map the reference 50% blur setting to a 4 px starting radius.
- Clarified that the live UI uses the OpenGL callback; the native D3D11 shared surface is not yet composited into egui.


## 2.1.0 — Native D3D11 bootstrap

- Added a Windows-only native bridge that creates a hardware D3D11 device and immediate context.
- Added runtime HLSL compilation (`PSMain`, `ps_4_0`) using `D3DCompile`.
- Added creation and lifetime management for compiled D3D11 vertex and pixel shaders.
- Added a startup status indicator for successful D3D11 device + shader initialization.
- Kept the existing egui_glow presentation path and opt-in desktop capture unchanged for this milestone.

### Not yet implemented

- Windows Graphics Capture frame-pool integration.
- GPU-native desktop frame transfer / shared D3D11 texture.
- D3D11 swap-chain or composition surface integrated into the app window.
- Drawing glass panels with the compiled pixel shader.

The D3D11 bootstrap is a real native initialization step, but it is not yet the active window renderer.
- Added graceful fallback: failure to initialize D3D11 is shown in the UI and does not prevent the existing app path from starting.


## 2.1.0 — 2026-12-16
- Added a shareable BGRA8 D3D11 render-target texture and DXGI shared-handle export.
- Added explicit render-target clear operation and HRESULT error reporting.
- Linked DXGI in the Windows native build.
- This is not yet a visible glass compositor; egui_glow does not import the shared handle.

## 2.2.0 — HLSL GPU execution path
- Added a D3D11 full-screen material pass that uploads the latest captured RGBA frame to a GPU texture, binds the compiled HLSL shaders, and draws into the shared render target.
- Added a dynamic constant buffer for material parameters and a linear-clamp sampler.
- Reuses the shared render surface while its dimensions remain unchanged.
- The current presentation path is still not wired into the visible egui window; this milestone executes the material into a shareable GPU texture.
- Windows compilation/runtime validation remains outstanding.

## 2.2.1 build-fix follow-up
- Fixed the Rust/C++ D3D11 render parameter count: the HLSL bridge consumes both `shadow` and `bulge`, so both values are now passed explicitly.
- Added a Windows GitHub Actions workflow that checks, tests, builds the release executable, and publishes it as a workflow artifact.
- Windows compilation and GPU runtime validation still require a Windows runner; they have not been executed in this environment.
