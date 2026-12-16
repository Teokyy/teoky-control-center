# TEOKY Control Center

Windows 11 desktop productivity app built with Rust, egui/eframe and SQLite.

## Current development baseline

The current local development archive is **2.2.0 — HLSL GPU pass**. It is a prototype, not a verified Windows build. The native D3D11 renderer and desktop-capture path still require integration and runtime validation on Windows hardware.

## Principles

- Local-first task and finance data (SQLite).
- No telemetry or hidden data transfers.
- No keylogging, microphone or camera access.
- Standard resizable Windows window; no always-on-top behavior.
- Glass material should be inspired by Glass Dock's visual appearance, implemented independently.

## Build locally

Requires the Rust stable toolchain and the MSVC C++ build tools on Windows.

```powershell
cargo check
cargo test
cargo build --release
```

## CI

GitHub Actions runs Windows checks on pushes and pull requests.
