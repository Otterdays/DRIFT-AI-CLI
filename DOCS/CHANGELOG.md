# Changelog

## v0.1.0 - Phase 0 Complete (2026-01-30)

### Features
- **Engine Core:** Implemented Rust-based rendering engine achieving <2ms frame latencies.
- **Dual-Process Arch:** Successfully wired up Rust Renderer and Deno Agent.
- **PTY Bridge:** Integrated `portable-pty` for real interactive shell sessions within the TUI.
- **Wire Protocol:** Established TCP JSON streaming between Agent and Renderer.
- **UI:** Basic 3-pane layout (Status, Shell, Agent Output) with FPS counters.

### Infrastructure
- Created `builder/` toolchain (`dev.bat`, `build.bat`).
- Established `DOCS/` structure.
