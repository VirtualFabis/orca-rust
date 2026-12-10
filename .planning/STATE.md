# STATE.md — Project Memory

## Current Status
**Phase:** 0 (Foundation) — Not Started
**Active Workstream:** None
**Last Updated:** 2026-12-10

---

## Decisions Log

| Date | Decision | Context | Alternatives Considered |
|------|----------|---------|------------------------|
| 2026-12-10 | UI Framework: GPUI | Zed's GPU-accelerated Rust UI; pure Rust, high performance | Tauri, egui, iced, dioxus, slint |
| 2026-12-10 | Async Runtime: tokio | Industry standard, best ecosystem | async-std |
| 2026-12-10 | PTY Backend: portable-pty | Cross-platform, used by wezterm/Alacritty | wezterm pty directly, custom |
| 2026-12-10 | Browser Engine: wry (native webviews) | WebView2 (Win), WKWebView (macOS), WebKitGTK (Linux); mature, Tauri-maintained; embed as child window in GPUI | Servo, WPE WebKit, Tauri WebView |
| 2026-12-10 | Git Backend: gix | Pure Rust, no C deps, memory-safe | git2-rs (libgit2) |
| 2026-12-10 | SSH Library: russh | Pure Rust, async-native | ssh2-rs (libssh2) |
| 2026-12-10 | Persistence: SQLite + sqlx | Compile-time checks, async, mature | redb, sled, multiple |
| 2026-12-10 | IPC/RPC: Custom (tokio + serde + Unix socket/named pipe) | Lightweight, full control, Rust-native | gRPC/tonic, tarpc, capnp |

---

## Architecture Summary

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                           orca-rust Workspace                                │
├─────────────────────────────────────────────────────────────────────────────┤
│  orca-core      │ Core types, traits, errors, ID generation                 │
│  orca-ipc       │ Protocol definitions, serialization, transport traits     │
│  orca-git       │ Git operations (gix wrapper)                              │
│  orca-ssh       │ SSH operations (russh wrapper)                            │
│  orca-terminal  │ PTY management, terminal buffer, VT parser, GPU renderer  │
│  orca-browser   │ Embedded browser (wry: native webviews)   │
│  orca-runtime   │ Daemon: worktrees, sessions, agents, IPC servers, config  │
│  orca-cli       │ `orca` CLI binary (clap)                                  │
│  orca-ui        │ GPUI frontend application                                 │
│  orca-plugins   │ WASM plugin runtime (wasmtime), host API (WIT)            │
│  orca-bots      │ Bot platform (triggers, memory, security)                 │
│  orca-cloud     │ Cloud relay server, push gateway                          │
│  orca-mobile    │ Mobile pairing/transport types (shared with mobile app)   │
│  orca-integration│ Integration tests, e2e tests                             │
└─────────────────────────────────────────────────────────────────────────────┘
```

### Process Model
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
             │  Processes  │                                     │  (portable-  │  │  (russh)    │
             │ (Claude,    │                                     │   pty)      │  │             │
             │  Codex,...) │                                     └─────────────┘  └─────────────┘
             └─────────────┘
```

### Data Flow
1. **User Action** (UI) → IPC Command → Runtime
2. **Runtime** → Spawns PTY/Agent/SSH → Returns handle/ID
3. **Runtime** → Streams events (terminal output, agent status) → UI via IPC
4. **CLI** → IPC → Runtime (same as UI)
5. **Mobile** → WebSocket → Cloud Relay → WebSocket → Runtime

---

## Open Questions / Blockers

| ID | Question | Status | Owner |
|----|----------|--------|-------|
| Q1 | GPUI minimum version / compatibility policy | Open | — |
| Q2 | wry GPUI embedding strategy — child HWND/NSView/GtkWidget management | Open | — |
| Q3 | Terminal GPU renderer: port from Zed/Alacritty or build new? | Open | — |
| Q4 | Plugin WASM component model vs core WASM? | Open | — |
| Q5 | Cross-platform installer strategy (cargo-dist vs custom)? | Open | — |
| Q6 | Mobile app: same repo (workspace) or separate? | Open | — |
| Q7 | Cloud relay: self-hosted only or hosted option? | Open | — |

---

## Next Actions

1. **Initialize Cargo workspace** (Phase 0)
   - Create `Cargo.toml` with workspace members
   - Add `orca-core`, `orca-ipc` as first crates
   - Set up GitHub Actions CI

2. **Define core traits** in `orca-core`
   - `Worktree`, `Session`, `Terminal`, `Agent`, `Repository`
   - Error types with `thiserror`
   - ID generation (ULID or UUIDv7)

3. **Design IPC protocol** in `orca-ipc`
   - Method namespace taxonomy
   - Serialization format (bincode vs msgpack)
   - Transport trait + Unix/Windows/WS implementations

---

## Useful References

- **Original Orca:** https://github.com/stablyai/orca
- **GPUI:** https://github.com/zed-industries/zed/tree/main/gpui
- **portable-pty:** https://github.com/wez/portable-pty
- **wry:** https://github.com/tauri-apps/wry
- **gix:** https://github.com/Byron/gitoxide
- **russh:** https://github.com/russh/russh
- **sqlx:** https://github.com/launchbadge/sqlx
- **wasmtime:** https://github.com/bytecodealliance/wasmtime
- **vte:** https://github.com/alacritty/vte
- **cosy-text:** https://github.com/zed-industries/zed/tree/main/cosy-text

---

## Environment

- **Rust:** 1.82+ (stable)
- **OS:** Windows 11, macOS 14+, Ubuntu 22.04+
- **GPU:** Vulkan 1.2+ / Metal / DX12
- **Node:** 20+ (for mobile app only)
- **pnpm:** 9+ (for mobile app only)