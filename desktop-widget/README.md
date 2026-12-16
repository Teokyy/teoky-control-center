# TEOKY Desktop Widget

Native Windows 11 desktop task widget written in Rust.

## First functional milestone

- Runs as a standalone, normal, movable desktop window; it is not attached to the taskbar or forced above other applications.
- Restores the last saved window position and clamps it to the visible screen area.
- Uses the Windows 11 system transient backdrop and rounded corners; no desktop screenshots or CPU frame copies.
- SQLite persistence under the Windows application data directory.
- Shows up to eight tasks. Click a task to toggle completion.
- Press **N** to add a task, **Enter** to save, **Esc** to cancel.
- No WebView, polling loop, or continuous animation loop.

## Build on Windows 11

Install Rust stable and Visual Studio C++ Build Tools, then run:

    cargo check --manifest-path desktop-widget/Cargo.toml
    cargo test --manifest-path desktop-widget/Cargo.toml
    cargo build --release --manifest-path desktop-widget/Cargo.toml

This milestone establishes the actual desktop-hosted task widget. Multi-monitor placement, Explorer restart recovery, startup registration, due-date editing and custom GPU glass shaders still require implementation and Windows runtime validation.
