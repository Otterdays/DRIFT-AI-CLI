# Drift 🌀

> *Flow state, actualized.*

A low-latency, event-driven AI coding terminal. Sub-millisecond rendering meets intelligent agents.

## Architecture

```
┌─────────────────┐     gRPC/driftwire      ┌─────────────────┐
│   Renderer      │◄──────────────────────►│   Agent Host    │
│   (Rust)        │                         │   (Deno/TS)     │
│                 │                         │                 │
│ • Cell grid     │                         │ • LLM calls     │
│ • ANSI emission │                         │ • Tool exec     │
│ • Input handling│                         │ • Context mgmt  │
└─────────────────┘                         └─────────────────┘
```

## Quick Start

```bash
# Renderer (Rust)
cd renderer && cargo run

# Agent (Deno)
cd agent && deno task dev
```

## Status

🚧 **Phase 0: Core Engine** - In Progress

---

*Technical Specification: See [whitepaper.md](./whitepaper.md)*
