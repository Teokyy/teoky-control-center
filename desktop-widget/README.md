# TEOKY Desktop Widget

Native Windows 11 desktop task widget written in Rust.

## First functional milestone

- Runs as a standalone, movable desktop window (340 px wide, height adjusts to content); it is not attached to the taskbar or forced above other applications.
- Restores the last saved window position and clamps it to the visible screen area.
- Extends the Windows 11 system transient (acrylic) backdrop through the client area, with dark mode and rounded corners; reports DWM setup failures instead of silently showing a plain panel.
- Uses a compact task list of up to four items; window height follows the number of tasks and expands only while adding a task or showing an error.
- SQLite persistence under the Windows application data directory.
- Shows up to eight tasks. Click a task to toggle completion.
- Press **N** to add a task, **Enter** to save, **Esc** to cancel.
- No WebView, polling loop, or continuous animation loop.

## Build on Windows 11

Install Rust stable and Visual Studio C++ Build Tools, then run:

    cargo check --manifest-path desktop-widget/Cargo.toml
    cargo test --manifest-path desktop-widget/Cargo.toml
    cargo build --release --manifest-path desktop-widget/Cargo.toml

This milestone establishes a normal desktop-window widget with the system-provided Windows glass material. Multi-monitor placement, Explorer restart recovery, startup registration, due-date editing, custom GPU glass shaders, and visual confirmation on Windows 11 hardware remain future work.
