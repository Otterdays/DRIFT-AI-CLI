# Drift 🌀 - Project Summary

**Tagline:** Flow state, actualized. A low-latency, event-driven AI coding terminal.

## Current Status
**Phase:** Phase 0 (The Engine) - **COMPLETE** ✅
**Version:** 0.1.0 pre-alpha

## Core Components
1. **Renderer (Rust):** High-performance TUI using `ratatui` with custom cell-based diffing. Running at <2ms frame times.
2. **Agent Host (Deno):** Sandboxed TypeScript runtime for AI logic. Connected via TCP wire protocol.
3. **PTY Bridge:** Native terminal emulation via `portable-pty`.
4. **Wire Protocol:** JSON-RPC over TCP for bidirectional streaming.

## Milestones
- [x] **Phase 0: Engine** - Build the "Ferrari" chassis. (Completed Jan 30, 2026)
- [ ] **Phase 1: Solo Mode** - Context layers, file editing, checkpoints.
- [ ] **Phase 2: The Collective** - Multiplayer CRDTs.
- [ ] **Phase 3: The OS** - Cloud persistence & plugins.

## Quick Links
- [Technical Whitepaper](../whitepaper.md)
- [Roadmap](../tech_roadmap.md)
- [Architecture](./ARCHITECTURE.md)
- [Changelog](./CHANGELOG.md)
