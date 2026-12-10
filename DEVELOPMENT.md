# Development Guide

This guide covers setting up the development environment, common workflows, and best practices for contributing to orca-rust.

## Prerequisites

### Required Tools

| Tool | Version | Installation |
|------|---------|--------------|
| Rust | 1.82+ (stable) | [rustup](https://rustup.rs/) |
| Node.js | 20+ | [nodejs.org](https://nodejs.org/) (for mobile only) |
| pnpm | 9+ | `npm install -g pnpm` (for mobile only) |
| Git | 2.40+ | System package manager |

### Rust Components

The `rust-toolchain.toml` pins the toolchain. Install components:

```bash
rustup component add clippy rustfmt rust-analyzer
rustup target add x86_64-pc-windows-msvc x86_64-apple-darwin aarch64-apple-darwin x86_64-unknown-linux-gnu aarch64-unknown-linux-gnu
```

### Optional Tools

```bash
# Development tools
cargo install cargo-audit cargo-outdated cargo-tree cargo-deny lefthook just

# GPUI dependencies (Linux)
# Ubuntu/Debian: sudo apt install libvulkan-dev libxcb-shape0-dev libxcb-xfixes0-dev libxkbcommon-dev
# Fedora: sudo dnf install vulkan-devel libxcb-devel xcb-util-shape-devel xcb-util-xfixes-devel libxkbcommon-devel
```

## Quick Start

```bash
# Clone repository
git clone https://github.com/your-org/orca-rust.git
cd orca-rust

# Build everything
just build

# Run tests
just test

# Run CLI
just run

# Run daemon
just run-serve

# Run UI (requires GPU)
just run-ui
```

## Common Tasks

### Code Quality

```bash
# Check formatting
just fmt-check

# Format code
just fmt

# Run clippy (warnings as errors)
just clippy

# Auto-fix clippy issues
just clippy-fix

# Security audit
just audit
```

### Testing

```bash
# All tests
just test

# Unit tests only
just test-unit

# Integration tests
just test-integration

# With output
cargo test --workspace -- --nocapture
```

### Documentation

```bash
# Generate docs
just doc

# Generate and open in browser
just doc-open
```

## Project Structure

```
orca-rust/
├── Cargo.toml              # Workspace root
├── rust-toolchain.toml     # Pinned toolchain
├── justfile               # Task runner
├── lefthook.yml           # Pre-commit hooks
├── DEVELOPMENT.md         # This file
├── .github/
│   └── workflows/
│       └── ci.yml         # GitHub Actions CI
├── orca-core/             # Core types, traits, errors
├── orca-ipc/              # IPC protocol, serialization, transport
├── orca-git/              # Git operations (gix)
├── orca-ssh/              # SSH operations (russh)
├── orca-terminal/         # PTY/terminal (portable-pty)
├── orca-browser/          # Embedded browser (wry)
├── orca-runtime/          # Daemon runtime
├── orca-cli/              # CLI binary
├── orca-ui/               # GPUI frontend
├── orca-plugins/          # Plugin system (wasmtime)
├── orca-bots/             # Bot platform
├── orca-cloud/            # Cloud relay
├── orca-mobile/           # Mobile types
└── orca-integration/      # Integration tests
```

## Architecture Overview

```
┌─────────────────┐     IPC (Unix socket / Named pipe / WS)     ┌─────────────────┐
│   orca-ui       │ ◄─────────────────────────────────────────► │  orca-runtime   │
│  (GPUI App)     │                                             │   (Daemon)      │
└─────────────────┘                                             └────────┬────────┘
                                                                          │
                     ┌────────────────────────────────────────────────────┼────────────────┐
                     │                    Spawns/Manages                    │                │
                     ▼                                                    ▼                ▼
              ┌─────────────┐                                     ┌─────────────┐  ┌─────────────┐
              │   Agent     │                                     │   PTY       │  │   SSH       │
              │  Processes  │                                     │  (portable- │  │  (russh)    │
              │ (Claude,    │                                     │   pty)      │  │             │
              │  Codex,...) │                                     └─────────────┘  └─────────────┘
              └─────────────┘
```

## IDE Setup

### VS Code

Install recommended extensions (from `.vscode/extensions.json`):
- `rust-lang.rust-analyzer`
- `tamasfe.even-better-toml`
- `vadimcn.vscode-lldb` (debugging)

Settings (`.vscode/settings.json`):
```json
{
  "rust-analyzer.checkOnSave.command": "clippy",
  "rust-analyzer.checkOnSave.allTargets": true,
  "editor.formatOnSave": true,
  "editor.defaultFormatter": "rust-lang.rust-analyzer"
}
```

### Rust Analyzer Configuration

Create `rust-analyzer.toml` in project root:
```toml
[cargo]
target = "x86_64-pc-windows-msvc"  # Adjust for your platform
```

## Debugging

### CLI Debugging

```bash
# Build with debug symbols
cargo build --bin orca

# Run with debugger
rust-gdb target/debug/orca
# or
lldb target/debug/orca
```

### Logging

Set log level:
```bash
RUST_LOG=debug cargo run --bin orca -- worktree list
RUST_LOG=orca_runtime=trace cargo run --bin orca -- serve
```

### GPUI Debugging

GPUI uses `tracing` for logging. Enable GPU debug layer:
```bash
RUST_LOG=gpui=debug cargo run --bin orca-ui
```

## Adding New Crates

1. Create directory: `mkdir -p orca-newcrate/src`
2. Add `Cargo.toml` with workspace dependencies
3. Add `src/lib.rs` with crate documentation
4. Add to workspace `Cargo.toml` members
5. Run `cargo check --workspace` to verify

## Cross-Platform Notes

### Windows
- Use MSVC toolchain (default)
- Named pipes for IPC
- ConPTY for terminals
- WebView2 for browser (installed automatically by wry)

### macOS
- Requires Xcode Command Line Tools
- Unix sockets for IPC
- WKWebView for browser
- Notarization for distribution

### Linux
- Requires Vulkan SDK and XCB/Wayland libraries
- Unix sockets for IPC
- WebKitGTK for browser
- AppImage/Flatpak for distribution

## GPUI Specifics

GPUI is pre-1.0 and pinned to a specific commit. To update:

1. Update the `rev` in `Cargo.toml` workspace dependencies
2. Run `cargo update -p gpui -p cosy-text`
3. Fix any breaking changes
4. Test on all platforms

## Common Issues

### Build Failures

**Missing system dependencies (Linux):**
```bash
sudo apt install libvulkan-dev libxcb-shape0-dev libxcb-xfixes0-dev libxkbcommon-dev pkg-config
```

**GPUI compilation errors:**
- Ensure you're using the pinned commit
- Check for Rust version compatibility

**wry/WebView2 issues (Windows):**
- Ensure WebView2 Runtime is installed
- Try `cargo clean` and rebuild

### Test Failures

**Flaky integration tests:**
- Run tests in isolation: `cargo test --package orca-integration -- --test-threads=1`
- Check for port conflicts (WebSocket on 6768)

## Contributing

### Commit Convention

Use conventional commits:
```
feat: add new worktree create command
fix: resolve terminal resize race condition
docs: update DEVELOPMENT.md with GPUI setup
refactor: simplify IPC transport trait
test: add unit tests for ID generation
chore: update dependencies
```

### Pull Request Process

1. Create feature branch from `main`
2. Make changes with tests
3. Run `just ci` locally (fmt, clippy, test, audit)
4. Open PR with description
5. CI must pass
6. Code review required
7. Squash merge

### Code Style

- Follow Rust API Guidelines
- Document all public APIs (`///` comments)
- Use `thiserror` for library errors, `anyhow` for applications
- Prefer `async_trait` for trait methods
- Minimize `unsafe` (only FFI boundaries)

## Resources

- [Original Orca](https://github.com/stablyai/orca)
- [GPUI](https://github.com/zed-industries/zed/tree/main/gpui)
- [portable-pty](https://github.com/wez/portable-pty)
- [wry](https://github.com/tauri-apps/wry)
- [gix](https://github.com/Byron/gitoxide)
- [russh](https://github.com/russh/russh)
- [sqlx](https://github.com/launchbadge/sqlx)
- [wasmtime](https://github.com/bytecodealliance/wasmtime)

## Getting Help

- Check existing issues and discussions
- Ask in team chat
- Create a GitHub issue with reproduction steps