# TEOKY Dock — native Windows rewrite

This directory is a clean Windows-native implementation. It does not depend on egui, eframe, WebView2, screenshots, OpenGL, or a CPU desktop-frame pipeline.

## Build

Requirements: Windows 11, Visual Studio 2022 C++ workload, CMake 3.24+.

```powershell
cmake -S native-dock -B native-dock/build -A x64
cmake --build native-dock/build --config Release
```

The current executable is a native Win32 dock shell using D3D11 and a DirectComposition composition swap chain. It starts as a compact bottom-centred surface and closes to the notification area. Right-click the tray icon to reopen or exit.

## Current scope

This is the clean native shell and composition baseline, not the finished Glass Dock material. The next implementation stage is Windows Graphics Capture with a bounded D3D11 frame pool and GPU-only crop/processing. The old egui/screenshot/readback implementation is intentionally not linked into this project.
