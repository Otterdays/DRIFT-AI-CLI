# Security Bill of Materials (SBOM)

## Rust Renderer (`/renderer`)

| Package | Version | Purpose |
|---------|---------|---------|
| `ratatui` | 0.29 | Terminal UI Framework |
| `crossterm` | 0.28 | Terminal Events/Input |
| `portable-pty` | 0.8 | Cross-platform Pseudo-Terminal support |
| `tokio` | 1.0 | Async runtime (features=["full"]) |
| `serde_json` | 1.0 | JSON serialization/parsing |
| `tonic` | 0.12 | gRPC (Dependency present, currently using TCP fallback) |
| `prost` | 0.13 | Protocol Buffers |

## Agent Host (`/agent`)

| Runtime | Version | Security Model |
|---------|---------|----------------|
| **Deno** | Latest | Sandboxed (Explicit `--allow-net`, `--allow-read`, `--allow-env`) |

*Note: Deno dependencies are managed via `import_map` or remote URLs. Currently using standard library or minimal imports.*
