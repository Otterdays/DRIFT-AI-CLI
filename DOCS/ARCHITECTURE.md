# Drift Architecture

## System Overview

Drift uses a **dual-process architecture** to separate high-frequency rendering from heavy AI/business logic.

```mermaid
graph TD
    User[User Input] -->|Events| Renderer[Rust Renderer]
    Renderer -->|Draw| Terminal[Terminal Display]
    
    subgraph "Process Process A: Renderer (Rust)"
        Renderer
        Grid[Cell Grid]
        PTY[PTY Bridge]
    end
    
    subgraph "Process B: Agent Host (Deno)"
        Agent[Agent Runtime]
        LLM[LLM Orchestrator]
    end
    
    Renderer <-->|TCP/Wire Protocol| Agent
    PTY <-->|Shell I/O| Shell[System Shell (cmd/bash)]
```

## Components

### 1. The Renderer (Rust)
- **Role:** Immediate-mode TUI engine. Owns the screen.
- **Key Tech:** `ratatui`, `crossterm`, `portable-pty`.
- **Logic:** 
  - Adaptive Event Loop (`event_loop.rs`): Handles Resize, Input, and Tick events.
  - Cell Grid (`grid.rs`): Double-buffered dirty-rect tracking optimization.
  - Wire Client (`wire.rs`): Async TCP receiver for agent messages.
  - PTY Bridge (`pty.rs`): Spawns and pipes actual shell process.

### 2. The Agent Host (Deno)
- **Role:** AI "Brain". Handles tool use, context, and LLM calls.
- **Key Tech:** Deno runtime (secure sandbox).
- **Communication:** Speaks JSON-RPC to the renderer.
- **Current State:** Streaming mock tokens & status updates.

### 3. The Wire Protocol
- **Format:** JSON-line delimited messages.
- **Transport:** TCP (Localhost).
- **Schema:**
  ```json
  { "type": "token", "payload": "...", "seq": 1 }
  ```

## Data Flow
1. **User Types:** Keystrokes -> Renderer -> PTY Bridge -> Shell.
2. **Shell Responds:** Output -> PTY Bridge -> Renderer -> Screen Buffer.
3. **Agent Streams:** LLM Token -> Agent Host -> Wire Protocol -> Renderer -> Agent Pane.

## Build System
- **Builder:** Custom batch scripts in `builder/`.
- **Artifacts:** `dist/drift-renderer.exe` + `dist/drift-agent.exe`.
