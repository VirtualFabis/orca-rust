# Phase 0: Foundation — Execution Plan

## Overview
Establish the Cargo workspace, CI/CD pipeline, core types/traits, and development environment for the orca-rust rewrite.

**Duration:** 2 weeks
**Dependencies:** None
**Mode:** Standard (horizontal layers)

---

## Phase Deliverables (from ROADMAP.md)

- [ ] `Cargo.toml` workspace with 15+ crates
- [ ] `orca-core`: `Error`, `Result`, `Id` types, traits (`Worktree`, `Session`, `Terminal`, `Agent`)
- [ ] `orca-ipc`: Protocol definitions, serialization (bincode/msgpack), transport traits
- [ ] GitHub Actions: `cargo check`, `cargo test`, `cargo clippy`, `cargo fmt`, `cargo audit`
- [ ] `rust-toolchain.toml` (stable + components)
- [ ] `justfile` / `Makefile` for common tasks
- [ ] `DEVELOPMENT.md` with setup instructions
- [ ] Pre-commit hooks (lefthook)

---

## Task Breakdown

### Wave 1: Workspace Foundation (Day 1-2)
*Independent tasks that can run in parallel*

#### Task 1.1: Create Cargo Workspace Root
- [ ] Create `Cargo.toml` at workspace root with:
  - `resolver = "2"`
  - `workspace.members` listing all 15 crates
  - `workspace.dependencies` for shared deps (tokio, serde, thiserror, anyhow, tracing, uuid/ulid, bincode, etc.)
  - `workspace.exclude` for non-crate directories
- [ ] Create `Cargo.lock` (will be generated on first build)

#### Task 1.2: Create Crate Skeletons
- [ ] Create each crate directory with minimal `Cargo.toml`:
  - `orca-core/`
  - `orca-ipc/`
  - `orca-git/`
  - `orca-ssh/`
  - `orca-terminal/`
  - `orca-browser/`
  - `orca-runtime/`
  - `orca-cli/`
  - `orca-ui/`
  - `orca-plugins/`
  - `orca-bots/`
  - `orca-cloud/`
  - `orca-mobile/`
  - `orca-integration/`
- [ ] Each crate: `src/lib.rs` with `//!` crate documentation

#### Task 1.3: Rust Toolchain Configuration
- [ ] Create `rust-toolchain.toml` with:
  - `channel = "stable"`
  - `components = ["clippy", "rustfmt", "rust-analyzer"]`
  - `targets` for cross-compilation

#### Task 1.4: Justfile / Makefile
- [ ] Create `justfile` with recipes for:
  - `build` - `cargo build --workspace --release`
  - `check` - `cargo check --workspace`
  - `test` - `cargo test --workspace`
  - `clippy` - `cargo clippy --workspace -- -D warnings`
  - `fmt` - `cargo fmt --all -- --check`
  - `audit` - `cargo audit`
  - `doc` - `cargo doc --workspace --no-deps`
  - `clean` - `cargo clean`
  - `generate-lock` - `cargo generate-lockfile`

---

### Wave 2: Core Types & Traits (Day 3-5)
*Sequential within wave, depends on Wave 1*

#### Task 2.1: orca-core — Error & Result Types
- [ ] Define `Error` enum with `thiserror` covering:
  - `Io`, `Serialization`, `Transport`, `Protocol`, `Config`, `NotFound`, `InvalidInput`, `Internal`
- [ ] Type alias `Result<T> = std::result::Result<T, Error>`
- [ ] Add `anyhow` for context in application code
- [ ] Unit tests for error construction and display

#### Task 2.2: orca-core — ID Generation
- [ ] Add `ulid` crate (or `uuid` with `v7` feature)
- [ ] Create `Id` newtype wrapper with `Display`, `Debug`, `Serialize`, `Deserialize`
- [ ] Implement `Id::new()` using ULID (monotonic, sortable)
- [ ] Domain-specific IDs: `WorktreeId`, `SessionId`, `TerminalId`, `AgentId`, `RepositoryId`
- [ ] Unit tests for ID generation, ordering, serialization

#### Task 2.3: orca-core — Core Traits
- [ ] Define `Worktree` trait: `id()`, `path()`, `repository()`, `branch()`, `status()`, `create()`, `delete()`, `switch()`
- [ ] Define `Session` trait: `id()`, `worktree_id()`, `agent_id()`, `terminal_id()`, `state()`, `attach()`, `detach()`, `logs()`
- [ ] Define `Terminal` trait: `id()`, `session_id()`, `size()`, `resize()`, `write()`, `read()`, `kill()`
- [ ] Define `Agent` trait: `id()`, `name()`, `command()`, `args()`, `env()`, `launch()`, `stop()`, `status()`
- [ ] Define `Repository` trait: `id()`, `path()`, `url()`, `worktrees()`, `discover()`
- [ ] All traits use `async_trait` for async methods
- [ ] Unit tests with mock implementations

#### Task 2.4: orca-core — Configuration Types
- [ ] Define `Config` struct with `Config::load()` using `config` crate
- [ ] Support layered config: `orca.yaml` (repo) + `~/.config/orca/config.toml` (user)
- [ ] Define schemas for: daemon, UI, terminal, agents, git, SSH, plugins

---

### Wave 3: IPC Protocol (Day 5-7)
*Depends on orca-core traits*

#### Task 3.1: orca-ipc — Protocol Definitions
- [ ] Define `Request` and `Response` enums with method namespaces:
  - `worktree.*` (create, list, delete, switch, prune, status)
  - `terminal.*` (create, resize, write, read, kill, list)
  - `agent.*` (launch, list, stop, status, accounts)
  - `session.*` (create, attach, detach, logs, list)
  - `git.*` (status, diff, commit, push, branch, log)
  - `ssh.*` (connect, exec, tunnel, disconnect)
  - `system.*` (status, config, shutdown, health)
- [ ] Use `serde` for serialization with `#[serde(tag = "method")]`

#### Task 3.2: orca-ipc — Serialization
- [ ] Implement `bincode` as primary serialization (compact, fast)
- [ ] Add `rmp-serde` (msgpack) as alternative for debugging
- [ ] Define `Codec` trait for pluggable serialization
- [ ] Unit tests for round-trip serialization

#### Task 3.3: orca-ipc — Transport Traits
- [ ] Define `Transport` trait: `connect()`, `send()`, `receive()`, `close()`
- [ ] Define `Listener` trait: `bind()`, `accept()`, `local_addr()`
- [ ] Implement `UnixSocketTransport` / `UnixSocketListener` (cfg unix)
- [ ] Implement `NamedPipeTransport` / `NamedPipeListener` (cfg windows)
- [ ] Implement `WebSocketTransport` / `WebSocketListener` (tokio-tungstenite)
- [ ] Connection framing: length-prefixed frames

---

### Wave 4: CI/CD & Dev Environment (Day 7-10)
*Can run partially in parallel with Wave 3*

#### Task 4.1: GitHub Actions Workflow
- [ ] Create `.github/workflows/ci.yml` with jobs:
  - `check` - `cargo check --workspace --all-targets`
  - `test` - `cargo test --workspace --all-targets`
  - `clippy` - `cargo clippy --workspace --all-targets -- -D warnings`
  - `fmt` - `cargo fmt --all -- --check`
  - `audit` - `cargo audit`
  - `doc` - `cargo doc --workspace --no-deps`
- [ ] Matrix strategy for OS: ubuntu-latest, macos-latest, windows-latest
- [ ] Matrix strategy for Rust toolchain: stable (from rust-toolchain.toml)
- [ ] Cache `~/.cargo/registry` and `target/`
- [ ] Fail fast on clippy warnings

#### Task 4.2: Development Documentation
- [ ] Create `DEVELOPMENT.md` with:
  - Prerequisites (Rust, Node/pnpm for mobile, system deps per OS)
  - Quick start: `just build`, `just test`, `just run`
  - IDE setup (rust-analyzer, VS Code extensions)
  - Debugging tips
  - Architecture overview
  - Contributing guidelines

#### Task 4.3: Pre-commit Hooks
- [ ] Create `lefthook.yml` with hooks:
  - `pre-commit`: `cargo fmt --check`, `cargo clippy -- -D warnings`
  - `pre-push`: `cargo test --workspace`
  - `commit-msg`: conventional commit validation
- [ ] Add `lefthook` installation to `DEVELOPMENT.md`

#### Task 4.4: Editor/IDE Configuration
- [ ] Create `.vscode/settings.json` with rust-analyzer settings
- [ ] Create `.vscode/extensions.json` recommending rust-analyzer, Even Better TOML
- [ ] Create `rustfmt.toml` for consistent formatting

---

### Wave 5: Integration & Verification (Day 10-14)
*All prior waves must complete*

#### Task 5.1: Workspace Build Verification
- [ ] Run `cargo build --workspace --release` — must succeed
- [ ] Run `cargo check --workspace` — must succeed
- [ ] Run `cargo test --workspace` — all tests pass
- [ ] Run `cargo clippy --workspace -- -D warnings` — clean
- [ ] Run `cargo fmt --all -- --check` — clean

#### Task 5.2: Cross-Platform Verification
- [ ] Verify CI passes on Linux, macOS, Windows (via GitHub Actions)
- [ ] Test `just` commands work on all platforms
- [ ] Verify `rust-toolchain.toml` is respected

#### Task 5.3: Documentation Review
- [ ] Verify `DEVELOPMENT.md` is accurate and complete
- [ ] Verify `cargo doc --workspace --no-deps` generates without warnings
- [ ] Check all public APIs have doc comments

#### Task 5.4: Phase Completion Checklist
- [ ] All ROADMAP.md deliverables checked off
- [ ] `STATE.md` updated with Phase 0 completion
- [ ] Commit all changes with conventional commit message
- [ ] Tag `v0.1.0-foundation`

---

## Verification Criteria

| Check | Command | Expected |
|-------|---------|----------|
| Workspace builds | `cargo build --workspace --release` | Success |
| All tests pass | `cargo test --workspace` | 100% pass |
| Clippy clean | `cargo clippy --workspace -- -D warnings` | No warnings |
| Format check | `cargo fmt --all -- --check` | Clean |
| Security audit | `cargo audit` | No vulnerabilities |
| Docs build | `cargo doc --workspace --no-deps` | Success |
| CI passes | GitHub Actions | All green |

---

## Dependencies Between Waves

```
Wave 1 (Workspace) 
    │
    ├──→ Wave 2 (Core Types) ──→ Wave 3 (IPC)
    │                                │
    └──────────→ Wave 4 (CI/Dev) ◄───┘
                      │
                      └──→ Wave 5 (Integration)
```

---

## Risk Mitigation

| Risk | Mitigation |
|------|------------|
| GPUI version instability | Pin GPUI to specific git commit in workspace dependencies |
| Cross-platform CI flakiness | Use `actions-rs/toolchain` with explicit components; test locally first |
| Dependency conflicts | Use `workspace.dependencies` strictly; avoid version overrides |
| Scope creep | Strictly follow ROADMAP.md deliverables; defer non-P0 items |

---

## Next Phase Preparation

Upon completion, Phase 1 (Runtime Core) will need:
- `orca-core` traits implemented
- `orca-ipc` protocol ready for daemon↔client communication
- CI/CD pipeline validating all crates
- Development environment documented for onboarding