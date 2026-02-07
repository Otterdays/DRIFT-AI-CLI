# Scratchpad

## Current Context
**Phase 0 Complete.** We have a working "engine" (Rust renderer + Deno agent + PTY). The car is built, the engine runs, but it doesn't "drive" yet (Agent is just mocking output, no real LLM connection).

## Immediate Next Steps (Phase 1 Start)
1. **Real LLM Connection:** Connect the Deno agent to OpenRouter/Anthropic functionality.
2. **Context System (L1):** Need to send the "screen content" from Renderer -> Agent so the AI can see what the user sees.
3. **Tool Use:** Implement the `run_command` and `edit_file` tools on the agent side.

## Technical Debt / TODOs
- [ ] Migrate JSON-RPC to strict gRPC (driftwire.proto exists but isn't strictly enforced yet).
- [ ] Implement `Grid::diff` logic (currently we just re-render, though `ratatui` handles some optimization).
- [ ] Handle window resize events more gracefully in the PTY.
