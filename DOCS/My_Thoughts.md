# My Thoughts

## 2026-01-30 - Phase 0 Retrospective

We moved incredibly fast. The decision to use `ratatui` + `crossterm` instead of rolling a raw ANSI engine from absolute zero saved us weeks, while still keeping the architecture "immediate mode" enough for our needs. 

The `portable-pty` crate was a win for Windows compatibility. It "just worked" with `cmd.exe`.

One architectural observation: The "Wire Protocol" is currently a simple TCP line-delimited JSON stream. The Whitepaper calls for gRPC. For now, JSON is easier to debug and lighter weight, but as we add binary data (snapshots, images), we might hit parsing limits. I'll stick with JSON for Phase 1 (Solo Mode) to keep velocity high, but we should revisit gRPC before Phase 2 (Multiplayer).

I am confident in the Rust/Deno split. It feels "correct". The renderer doesn't flinch when the agent pauses.

## Next Focus
The "Context Layering" (L1-L4) is the secret sauce. Now that we have the UI, I need to figure out how to efficiently serialize the "L1 Viewport" back to the agent without flooding the pipe. 
- Idea: Only send L1 Layout on "Enter" press or explicit invocation?
- Or streaming updates? Streaming might be too heavy. Let's stick to "on-demand" context for now.
