# Drift Builder Tools

## Scripts

| Script | Purpose |
|--------|---------|
| `dev.bat` | **Development mode** - Runs renderer + agent with cargo watch |
| `build.bat` | **Release build** - Compiles optimized binaries to `dist/` |
| `drift.bat` | **Launcher** - What ships to users (copied to dist/) |
| `clean.bat` | **Cleanup** - Removes all build artifacts |

## Development Workflow

```batch
:: Daily development
builder\dev.bat

:: Ready to test release build
builder\build.bat

:: Run the built version
dist\drift.bat

:: Start fresh
builder\clean.bat
```

## What Ships to Users

After `build.bat`, the `dist/` folder contains everything needed:

```
dist/
├── drift.bat           # User runs this
├── drift-renderer.exe  # Rust TUI (~5MB)
└── drift-agent.exe     # Deno compiled (~50MB)
```

Users just run `drift.bat` (or we can make an installer later).

## Requirements

- **Rust**: https://rustup.rs
- **Deno**: https://deno.land
