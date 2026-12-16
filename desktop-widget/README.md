# TEOKY Desktop Widget

Native Windows 11 desktop task widget written in Rust.

## First functional milestone

- Hosted on Explorer's desktop WorkerW layer: ordinary application windows cover it, and it is visible again when the desktop is exposed.
- Uses the Windows 11 system transient backdrop and rounded corners; no desktop screenshots or CPU frame copies.
- SQLite persistence in `%APPDATA%\\TEOKY\\desktop-widget.sqlite3`.
- Shows up to eight tasks. Click a task to toggle completion.
- Press **N** to add a task, **Enter** to save, **Esc** to cancel.
- No WebView, polling loop, or continuous animation loop.

## Build on Windows 11

Install Rust stable and Visual Studio C++ Build Tools, then run:

    cargo check --manifest-path desktop-widget/Cargo.toml
    cargo test --manifest-path desktop-widget/Cargo.toml
    cargo build --release --manifest-path desktop-widget/Cargo.toml

This milestone establishes the actual desktop-hosted task widget. Multi-monitor placement, Explorer restart recovery, startup registration, due-date editing and custom GPU glass shaders still require implementation and Windows runtime validation.
