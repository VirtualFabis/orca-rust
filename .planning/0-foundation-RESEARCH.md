# Phase 0: Foundation — Research Notes

## Overview
Phase 0 establishes the Cargo workspace, CI/CD pipeline, core types/traits, and development environment for the orca-rust rewrite.

## Research Areas

### 1. Cargo Workspace Structure
**Decision:** Use a flat workspace with 15+ crates as defined in ROADMAP.md
- `orca-core`, `orca-ipc`, `orca-git`, `orca-ssh`, `orca-terminal`, `orca-browser`
- `orca-runtime`, `orca-cli`, `orca-ui`, `orca-plugins`, `orca-bots`, `orca-cloud`
- `orca-mobile`, `orca-integration`

**Key findings:**
- Use `resolver = "2"` for better dependency resolution
- Workspace-level `workspace.dependencies` for shared deps
- Each crate should have its own `Cargo.toml` with minimal dependencies

### 2. CI/CD Pipeline (GitHub Actions)
**Requirements from ROADMAP.md:**
- `cargo check`, `cargo test`, `cargo clippy`, `cargo fmt`, `cargo audit`
- Cross-platform: Windows, macOS, Linux
- Multiple Rust targets: x86_64-windows, x86_64-macos, aarch64-macos, x86_64-linux, aarch64-linux

**Tools to use:**
- `actions-rs/cargo` for cargo commands
- `actions-rs/clippy-check` for clippy
- `actions-rs/audit-check` for cargo audit
- `rust-toolchain.toml` for pinned toolchain

### 3. Core Types and Traits (orca-core)
**From PROJECT.md and ROADMAP.md:**
- `Error`, `Result` types using `thiserror`/`anyhow`
- `Id` generation: ULID or UUIDv7 (prefer ULID for sorting)
- Traits: `Worktree`, `Session`, `Terminal`, `Agent`, `Repository`
- Zero `unsafe` in application code (enforced by clippy)

**Dependencies:**
- `thiserror` for error derive
- `anyhow` for error context
- `ulid` or `uuid` with `v7` feature for ID generation
- `serde` for serialization

### 4. IPC Protocol Design (orca-ipc)
**From ROADMAP.md:**
- Protocol definitions, serialization (bincode/msgpack), transport traits
- Method namespaces: `worktree.*`, `terminal.*`, `agent.*`, `session.*`, `git.*`, `ssh.*`, `system.*`

**Serialization choice:** bincode (compact, fast, Rust-native) with msgpack as alternative
**Transport:** tokio channels + Unix sockets (Linux/macOS) + named pipes (Windows) + WebSocket

### 5. Development Environment
**Files needed:**
- `rust-toolchain.toml` (stable + clippy, rustfmt, rust-analyzer)
- `justfile` or `Makefile` for common tasks
- `DEVELOPMENT.md` with setup instructions
- Pre-commit hooks (lefthook)
- `Cargo.lock` committed

### 6. Cross-Platform Considerations
- Windows: MSVC toolchain, ConPTY for terminals
- macOS: Xcode command line tools, notarization prep
- Linux: glibc 2.31+, Wayland/X11 support for GPUI

## Blockers/Open Questions
1. **GPUI version pinning** - GPUI is pre-1.0; need to pin specific commit/version
2. **wry GPUI embedding** - Child window management strategy needs prototype
3. **Terminal GPU renderer** - Port from Zed/Alacritty vs build new
4. **Installer strategy** - cargo-dist vs custom

## References
- Original Orca: https://github.com/stablyai/orca
- GPUI: https://github.com/zed-industries/zed/tree/main/gpui
- portable-pty: https://github.com/wez/portable-pty
- wry: https://github.com/tauri-apps/wry
- gix: https://github.com/Byron/gitoxide
- russh: https://github.com/russh/russh
- sqlx: https://github.com/launchbadge/sqlx
- wasmtime: https://github.com/bytecodealliance/wasmtime