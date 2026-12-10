# PROJECT.md — Orca Rust Rewrite

## Project Overview

**Name:** orca-rust  
**Description:** A from-scratch rewrite of the [stablyai/orca](https://github.com/stablyai/orca) Agent Development Environment (ADE) in idiomatic Rust, maintaining full feature parity while improving architecture, performance, concurrency, and maintainability.

**Original Project:** Orca — The AI Orchestrator for 100x builders. A desktop IDE for running multiple AI coding agents (Claude Code, Codex, Cursor, etc.) side by side in isolated git worktrees, with chat/terminal frontends, local/remote execution, diff review, embedded browser, CLI, mobile companion, and bot platform.

**Goal:** Produce a production-ready Rust implementation that matches or exceeds the original's capabilities with better memory safety, lower resource usage, robust error handling, and clean async concurrency.

---

## Architecture Decisions (Locked In)

| Layer | Choice | Rationale |
|-------|--------|-----------|
| **UI Framework** | **GPUI** (Zed's GPU-accelerated Rust UI) | Pure Rust, GPU-accelerated, immediate potential for high-performance IDE UX; younger ecosystem but aligns with "idiomatic Rust" goal |
| **Async Runtime** | **tokio** | Industry standard, best ecosystem, mature |
| **PTY/Terminal** | **portable-pty** | Cross-platform abstraction (Windows ConPTY, Unix pty), used by wezterm/Alacritty |
| **Browser Engine** | **wry** (native webviews) | WebView2 (Windows), WKWebView (macOS), WebKitGTK (Linux); mature, maintained by Tauri team; embed as child window/view in GPUI |
| **Git Backend** | **gix** | Pure Rust, no C deps, memory-safe, used by cargo |
| **SSH Library** | **russh** | Pure Rust, async/await native, no C deps |
| **Persistence** | **SQLite + sqlx** | Compile-time query checks, async, mature, ACID |
| **IPC/RPC** | **Custom (tokio channels + serde + Unix socket/named pipe)** | Lightweight, full control, Rust-native for CLI↔daemon and frontend↔backend |

---

## Target Feature Parity (from Original Orca)

### Core Desktop App
- [ ] Multi-process architecture (daemon + UI frontend)
- [ ] GPUI-based UI with split panes, tabs, workspaces
- [ ] GPU-accelerated terminal emulator (xterm.js-equivalent in GPUI)
- [ ] Code editor (Monaco-equivalent or gpui-component integration)
- [ ] Worktree sidebar, session management, quick open (cmd+p)

### Agent Orchestration
- [ ] Launch 27+ agents (Claude Code, Codex, Cursor, Gemini, Grok, OpenCode, etc.)
- [ ] Parallel worktrees — one per agent task
- [ ] Coordinator/worker orchestration (hand off big tasks to coordinator agent)
- [ ] Native chat UI + raw terminal mode, switch without losing context
- [ ] Agent status detection (working/idle) via OSC titles/hooks
- [ ] Desktop notifications, sounds, mobile push on agent idle

### Remote Execution
- [ ] SSH worktrees (russh-based)
- [ ] WSL support
- [ ] Cloud VM worktrees (on-demand)
- [ ] Self-hosted Orca server pairing
- [ ] Auto-reconnect, port forwarding

### Git & Review
- [ ] Worktree create/list/switch/delete
- [ ] Diff view with inline annotations/comments
- [ ] Send review feedback back to agent
- [ ] Draft commit messages/PRs from diff
- [ ] GitHub/Linear native integration (issues, PRs, boards)

### Browser Automation
- [ ] Embedded browser (wry: WebView2/WKWebView/WebKitGTK)
- [ ] Design Mode: click element → copy HTML/CSS/selector + screenshot
- [ ] Browser automation (click, fill, navigate, evaluate)
- [ ] Rich previews (images, PDFs, Markdown)

### CLI (`orca` command)
- [ ] Full scripting: `orca worktree create`, `orca terminal send`, `orca agent start`
- [ ] Runtime RPC server (Unix socket/named pipe + WebSocket)
- [ ] Headless `orca serve` mode
- [ ] Remote pairing via `--environment`, `--pairing-code`

### Mobile Companion
- [ ] React Native/Expo app (separate repo/workspace)
- [ ] Pairing/relay with desktop
- [ ] Push notifications on agent events
- [ ] Remote monitoring/control

### Bots Platform
- [ ] Slack, Linear, GitHub triggers
- [ ] Scheduled automations (cron, webhooks)
- [ ] Bot memory in Markdown (SOUL.md, MEMORY.md)
- [ ] Bot security model (review before execute)

### Plugin System
- [ ] Themes, editors, languages, panels
- [ ] Installation validation, sandboxing
- [ ] Community plugin registry

### Cloud/Relay Infrastructure
- [ ] WebSocket relay server
- [ ] Push gateway for mobile notifications
- [ ] Mobile↔desktop connectivity

---

## Non-Functional Requirements

- **Memory Safety:** Zero `unsafe` in application code (only in FFI boundaries for GPUI/WebKit/portable-pty)
- **Performance:** Lower memory footprint than Electron original; sub-100ms UI latency
- **Concurrency:** Lock-free where possible; tokio structured concurrency; no data races
- **Error Handling:** `Result`/`Option` everywhere; `thiserror`/`anyhow` for ergonomics; structured logging (tracing)
- **Cross-Platform:** Windows, macOS, Linux (Tier 1)
- **Build System:** Cargo workspace with modular crates
- **Testing:** Unit, integration, contract tests; property-based testing for core logic
- **Observability:** tracing + metrics (Prometheus) + structured logs

---

## Crate Workspace Structure (Planned)

```
orca-rust/
├── Cargo.toml (workspace)
├── orca-core/              # Core domain types, traits, errors
├── orca-runtime/           # Daemon/runtime service (worktrees, sessions, PTYs, agents)
├── orca-ipc/               # IPC protocol, RPC definitions, serialization
├── orca-cli/               # `orca` CLI binary
├── orca-git/               # Git operations (gix wrapper)
├── orca-ssh/               # SSH operations (russh wrapper)
├── orca-terminal/          # PTY/terminal management (portable-pty)
├── orca-browser/           # Embedded browser (wry: native webviews)
├── orca-ui/                # GPUI frontend application
├── orca-plugins/           # Plugin system (loading, sandboxing, API)
├── orca-bots/              # Bot platform (triggers, memory, execution)
├── orca-cloud/             # Cloud relay, push gateway
├── orca-mobile/            # Mobile pairing/transport (shared types)
└── orca-integration/       # Integration tests, e2e tests
```

---

## Success Criteria

1. **Functional Parity:** All major Orca features work equivalently
2. **Performance:** <50% memory usage of Electron app; faster startup
3. **Stability:** No crashes in 24h stress test with 10 parallel agents
4. **Developer Experience:** `cargo build --release` produces working binary; `cargo test` passes
5. **Cross-Platform:** Builds and runs on Windows, macOS, Linux