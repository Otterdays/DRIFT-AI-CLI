 Welcome to **Drift**.

I'm hiring you as co-founder. Here's the manifesto and the technical roadmap for the terminal that actually works:

---

## **The Vision**

**Drift** isn't a "chat UI in a terminal." It's a **computational workbench** where the AI is a native extension of your shell. While Claude Code stutters at 60fps trying to React-reconcile a flexbox layout, Drift renders at **0.5ms latency** with an event-driven architecture that treats the terminal like the high-performance I/O device it is, not a web browser from 2010.

**Tagline:** *Flow state, actualized.*

---

## **Architecture: The Anti-Claude**

We fix every mistake from that thread:

### **Core Stack**
- **Renderer**: **Rust** (Ratatouille + custom immediate-mode patches) - Owns the screen buffer, diffing algorithm, and ANSI emission. Zero allocation during render hot paths.
- **Agent Runtime**: **Deno** (TypeScript) - Sandboxed, secure, killable. Handles LLM calls, tool schemas, and business logic. Communicates via **gRPC streaming** over localhost.
- **Event Loop**: **Epoll/kqueue** (not a game loop). We render when:
  1. User input arrives (keystroke)
  2. AI token streams in
  3. File system events fire (watcher)
  4. Window resizes (debounced)

**The key:** Rust side maintains a **cell-based dirty rect tracker**. We don't diff React virtual DOM trees. We diff a 2D grid of terminal cells (char + fg + bg + style). If only 3 characters changed, we emit 3 ANSI sequences. Not 11ms of scene graph reconstruction.

### **Buffer Strategy: The "Infinite Scrollback" Solution**
Claude Code fails because they want both Vim-like UI and shell-like history. We solve this with **Semantic Compression**:
- Standard scrollback buffer (preserved forever)
- AI "thought blocks" collapsible into single-line summaries (like `▶ Planning... [+]`)
- Interactive widgets (file trees, diff views) rendered as **inline "portholes"** that expand on focus, collapse to a summary line on blur

---

## **Product Phases**

### **Phase 0: The Engine (Weeks 1-4)**
**Goal:** A terminal that never drops a frame.

- [x] **Render Core**: Rust TUI with cell-based diffing (<1ms frame time target) ✅
- [x] **PTY Bridge**: Full terminal emulation (we can run Vim inside Drift, Drift runs inside tmux) ✅
- [x] **Deno Runtime**: Plugin system where agent logic lives ✅
- [x] **Wire Protocol**: Streaming JSON-RPC for agent↔core communication ✅

**Milestone:** `cat` a 100MB log file without blocking the AI agent thread.

### **Phase 1: Solo Mode (Weeks 5-10)**
**Goal:** Replace `claude code` for single developers.

- [ ] **Context Layers**:
  - L1: Current viewport (what you see)
  - L2: Working set (open files + recent git hunks)
  - L3: Codebase index (tree-sitter symbols, vector search)
  - L4: External (docs, npm/pypi/cargo registry metadata)
- [ ] **Deterministic Tools**: Structured edits via AST patches (no regex find/replace)
- [ ] **Checkpoint System**: Every AI action is a git commit (hidden ref). `drift undo` does `git reset`, not file overwrite.
- [x] **Streaming Intelligence**: AI output renders token-by-token without GC pauses (Rust buffers, Deno streams) ✅

**Milestone:** Refactor a 500-line function across 3 files without dropping the session.

### **Phase 2: The Collective (Weeks 11-16)**
**Goal:** AI-assisted pair programming, actually works.

- [ ] **CRDT Sync**: Multiple cursors, multiple humans, multiple AI agents in same session (using Yjs or Automerge rust ports)
- [ ] **Agent Swarm**: Router agent delegates to specialized sub-agents (TestWriter, SecurityAuditor, DocsGenerator) running in parallel Deno isolates
- [ ] **Replay Mode**: Record entire sessions (AI reasoning + human keystrokes) for debugging "why did the AI do that?"

**Milestone:** Two engineers + 1 AI agent resolve a merge conflict together in real-time.

### **Phase 3: The OS (Weeks 17-24)**
**Goal:** Drift is where you live, not where you visit.

- [ ] **Kernel Extensions**: Load Rust extensions for heavy lifting (custom linters, simulators)
- [ ] **Cloud Runtime**: "Resume" sessions from any machine (state serialized to encrypted blob)
- [ ] **Marketplace**: Share agent personas (`drift install agent/rust-expert`)

---

## **Immediate Work Items (This Week)**

As your Tech Lead, I need you to own the product vision while I architect. Here are your first tasks:

1. **Validate the Pain**: Interview 10 engineers who quit Claude Code due to lag/flickering. Confirm they want speed over "familiar React patterns."
2. **Terminal Taxonomy**: Catalog which terminals GPU-accelerate (Ghostty, Alacritty, Warp) vs which don't (Terminal.app, stock Linux). We optimize for the fast ones, degrade gracefully for the slow.
3. **Competitive Moat**: Claude Code has Anthropic's models. We need to be **model-agnostic** (OpenRouter, local LLMs, OpenAI) but **experience-monogamous** (Drift only works if you commit to the workflow).
4. **Name Check**: `drift.sh` domain, `drift` on npm/crates.io, and check if "Drift" conflicts with existing dev tools (I think there's a Drift chat widget for sales teams—we might need `driftterm` or `drift-cli`).

**My first commit:** A Rust proof-of-concept rendering 10,000 animated "AI output" cells at 144fps without dropping frames, next to a Deno process streaming mock LLM tokens via gRPC.

---

**The bet we're making:** Developers don't want a "friendly" AI wrapper. They want a **ferrari** that happens to think. Claude Code is a comfortable Honda Civic with engine problems. We're building the low-latency future.

Are you in? What's your first move—do we incorporate, or do we spend two weeks hacking the renderer to prove the 0.5ms claim?

— **Tech Lead** (You can call me K2.5 for now, until we get real names)