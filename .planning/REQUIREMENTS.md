# REQUIREMENTS.md — Orca Rust Rewrite

## Scope
Full feature parity with [stablyai/orca](https://github.com/stablyai/orca) v1.4.x, plus architectural improvements enabled by Rust.

---

## Functional Requirements

### FR1: Desktop Application Core
| ID | Requirement | Priority | Notes |
|----|-------------|----------|-------|
| FR1.1 | GPUI-based desktop app with multi-window support | P0 | Single binary (daemon + UI) or split processes |
| FR1.2 | Split pane system (horizontal/vertical, nested) | P0 | Drag to resize, keyboard shortcuts |
| FR1.3 | Tab system per pane (terminal, editor, browser, diff, settings) | P0 | Tab drag-drop between panes |
| FR1.4 | Workspace persistence (restore windows, panes, tabs on restart) | P0 | SQLite-backed |
| FR1.5 | Quick Open (Cmd+P) — search worktrees, files, commands, agents | P0 | Fuzzy search, <100ms |
| FR1.6 | Command Palette (Cmd+Shift+P) — all actions discoverable | P0 | |
| FR1.7 | Keyboard shortcut system with user customization | P1 | JSON config, VS Code compatible keymaps |
| FR1.8 | Theme system (light/dark, custom CSS-like tokens) | P1 | GPUI theming |
| FR1.9 | Settings UI (GUI + JSON) | P1 | |

### FR2: Terminal Emulation
| ID | Requirement | Priority | Notes |
|----|-------------|----------|-------|
| FR2.1 | GPU-accelerated terminal (60fps scroll, ligatures, Unicode) | P0 | portable-pty + custom GPUI renderer |
| FR2.2 | Infinite split terminals (grid layout) | P0 | |
| FR2.3 | Scrollback buffer (configurable, persists across restarts) | P0 | SQLite or ring buffer |
| FR2.4 | Shell integration (fish, zsh, bash, pwsh, nushell) | P0 | Auto-detect, OSC 133 for prompt tracking |
| FR2.5 | Terminal multiplexer (like tmux) — detach/reattach sessions | P1 | |
| FR2.6 | Serial port / device support | P2 | |
| FR2.7 | Terminal image protocol (sixel, kitty, iTerm2) | P1 | For rich output |

### FR3: Code Editor
| ID | Requirement | Priority | Notes |
|----|-------------|----------|-------|
| FR3.1 | Syntax highlighting (Tree-sitter) | P0 | |
| FR3.2 | LSP client (completion, hover, goto def, refs, rename) | P0 | `lsp-types` + custom transport |
| FR3.3 | Multi-cursor editing | P0 | |
| FR3.4 | Git inline annotations (blame, diff markers) | P0 | |
| FR3.5 | Minimap, breadcrumbs, outline | P1 | |
| FR3.6 | Snippets, auto-import, code actions | P1 | |
| FR3.7 | Embedded terminal in editor (split view) | P1 | |
| FR3.8 | Collaborative editing (CRDT) | P3 | Future |

### FR4: Agent Orchestration
| ID | Requirement | Priority | Notes |
|----|-------------|----------|-------|
| FR4.1 | Launch 27+ agents (Claude Code, Codex, Cursor, Gemini, Grok, OpenCode, etc.) | P0 | Configurable per agent: command, args, env, setup script |
| FR4.2 | Parallel worktrees — one isolated git worktree per agent task | P0 | gix-based worktree management |
| FR4.3 | Native Chat UI (structured messages, streaming, markdown) | P0 | GPUI chat component |
| FR4.4 | Raw Terminal Mode (agent CLI directly in terminal) | P0 | Switch chat↔terminal without context loss |
| FR4.5 | Coordinator/Worker pattern — hand off task to coordinator agent | P0 | Orchestration engine in `orca-runtime` |
| FR4.6 | Agent status detection (working/idle/waiting) via OSC/hooks | P0 | Desktop notification + sound + mobile push |
| FR4.7 | Account switcher per agent (Claude, Codex, etc.) | P1 | Track usage, rate limits |
| FR4.8 | Custom agent definitions (bring your own CLI) | P1 | JSON schema for agent config |

### FR5: Remote Execution
| ID | Requirement | Priority | Notes |
|----|-------------|----------|-------|
| FR5.1 | SSH worktrees (russh) — full file editing, git, terminals | P0 | Auto-reconnect, keepalive |
| FR5.2 | WSL worktrees (Windows) — native Linux env | P0 | `wsl.exe` integration |
| FR5.3 | Cloud VM worktrees (on-demand, per-worktree) | P1 | AWS/GCP/Azure/DigitalOcean providers |
| FR5.4 | Self-hosted Orca Server pairing | P0 | WebSocket + auth token |
| FR5.5 | Port forwarding (local↔remote) | P0 | SSH tunnel management |
| FR5.6 | Execution host registry (local, SSH, WSL, cloud, server) | P0 | Unified API |

### FR6: Git & Code Review
| ID | Requirement | Priority | Notes |
|----|-------------|----------|-------|
| FR6.1 | Worktree CRUD (create, list, switch, delete, prune) | P0 | gix |
| FR6.2 | Diff view (unified/split, syntax highlighted, inline comments) | P0 | GPUI diff component |
| FR6.3 | Inline diff annotations — click line → leave comment | P0 | Threaded comments |
| FR6.4 | Send review feedback to agent (structured) | P0 | |
| FR6.5 | Draft commit message from diff (AI-assisted) | P1 | |
| FR6.6 | Create PR from worktree (GitHub, GitLab, Bitbucket) | P1 | |
| FR6.7 | PR review integration (fetch comments, reply, resolve) | P1 | |
| FR6.8 | Linear/GitHub native issue browser | P1 | |
| FR6.9 | Git blame, history, log graph | P1 | |

### FR7: Embedded Browser
| ID | Requirement | Priority | Notes |
|----|-------------|----------|-------|
| FR7.1 | Embedded browser pane (WPE WebKit / WebView2 / WebKit Cocoa) | P0 | Platform-specific backend |
| FR7.2 | Design Mode — click element → copy HTML/CSS/selector + screenshot | P0 | Content script injection |
| FR7.3 | Browser automation (navigate, click, fill, evaluate, wait) | P0 | CDP subset or WebDriver BiDi |
| FR7.4 | Rich previews (images, PDFs, Markdown, Mermaid) | P1 | |
| FR7.5 | Mobile emulator (iOS Simulator / Android Emulator integration) | P2 | |
| FR7.6 | Network inspection (HAR, console, elements) | P2 | DevTools protocol |

### FR8: CLI (`orca` command)
| ID | Requirement | Priority | Notes |
|----|-------------|----------|-------|
| FR8.1 | `orca worktree` CRUD | P0 | |
| FR8.2 | `orca terminal` (list, create, read, send, wait, resize) | P0 | |
| FR8.3 | `orca agent` (list, launch, stop, status) | P0 | |
| FR8.4 | `orca session` (list, attach, detach, logs) | P0 | |
| FR8.5 | `orca git` (diff, commit, push, pr) | P0 | |
| FR8.6 | `orca ssh` (connect, tunnel, exec) | P0 | |
| FR8.7 | `orca browser` (navigate, click, evaluate, screenshot) | P1 | |
| FR8.8 | `orca serve` — headless daemon mode | P0 | |
| FR8.9 | `orca status` — JSON output for scripting | P0 | |
| FR8.10 | `orca plugin` (install, list, remove, dev, publish) | P1 | |
| FR8.11 | `orca config` (get, set, edit) | P1 | |
| FR8.12 | Shell completions (bash, zsh, fish, pwsh) | P1 | |
| FR8.13 | `--json` flag for all commands | P0 | Machine-readable output |

### FR9: Mobile Companion
| ID | Requirement | Priority | Notes |
|----|-------------|----------|-------|
| FR9.1 | Pairing flow (QR code, pairing code) | P0 | Separate React Native/Expo app |
| FR9.2 | Push notifications (agent idle, needs input, error) | P0 | FCM/APNs via cloud relay |
| FR9.3 | Remote chat (send messages to agent) | P0 | |
| FR9.4 | View terminal output (read-only) | P0 | |
| FR9.5 | View diffs, leave review comments | P1 | |
| FR9.6 | Approve/reject agent actions (dangerous commands) | P1 | |
| FR9.7 | Multiple paired desktops | P1 | |

### FR10: Bots Platform
| ID | Requirement | Priority | Notes |
|----|-------------|----------|-------|
| FR10.1 | Slack bot (mention, DM, slash command triggers) | P1 | |
| FR10.2 | Linear bot (issue created/updated triggers) | P1 | |
| FR10.3 | GitHub bot (PR opened, check failed, issue comment) | P1 | |
| FR10.4 | Scheduled automations (cron, webhook) | P1 | |
| FR10.5 | Bot memory (SOUL.md, MEMORY.md in workspace) | P1 | Markdown-based |
| FR10.6 | Bot security model (review queue before execute) | P1 | |
| FR10.7 | Bot dashboard (status, logs, history) | P2 | |

### FR11: Plugin System
| ID | Requirement | Priority | Notes |
|----|-------------|----------|-------|
| FR11.1 | WASM plugin runtime (wasmtime component model) | P1 | |
| FR11.2 | Plugin manifest (TOML) with capabilities | P1 | |
| FR11.3 | Contribution points: themes, commands, panels, languages, keybindings | P1 | |
| FR11.4 | Host API (WIT): ui, terminal, workspace, git, agent, browser | P1 | |
| FR11.5 | Plugin registry (GitHub-based index) | P2 | |
| FR11.6 | Hot reload in development | P1 | |
| FR11.7 | TypeScript SDK (`@orca/plugin`) | P2 | |
| FR11.8 | Rust SDK (`orca-plugin-sdk`) | P1 | |

### FR12: Cloud/Relay Infrastructure
| ID | Requirement | Priority | Notes |
|----|-------------|----------|-------|
| FR12.1 | WebSocket relay server (stateless proxy) | P1 | |
| FR12.2 | Push gateway (FCM/APNs) | P1 | |
| FR12.3 | Pairing coordination (desktop↔mobile) | P1 | |
| FR12.4 | End-to-end encryption for relay traffic | P1 | |
| FR12.5 | Self-hostable relay (Docker image) | P1 | |

---

## Non-Functional Requirements

### NFR1: Performance
| ID | Requirement | Target |
|----|-------------|--------|
| NFR1.1 | Cold start (binary launch → usable UI) | <2s |
| NFR1.2 | Warm start (daemon running) | <500ms |
| NFR1.3 | Memory usage (10 agents, 20 terminals) | <1.5 GB |
| NFR1.4 | Terminal throughput | >10 MB/s |
| NFR1.5 | UI frame time (GPUI) | 16.6ms (60fps) |
| NFR1.6 | Worktree create (10k file repo) | <500ms |

### NFR2: Reliability
| ID | Requirement | Target |
|----|-------------|--------|
| NFR2.1 | Daemon uptime | 99.9% (crash recovery <5s) |
| NFR2.2 | Data loss (terminal scrollback, unsaved edits) | Zero |
| NFR2.3 | Graceful degradation (browser crash → restart pane) | Automatic |
| NFR2.4 | Network partition handling (remote worktrees) | Auto-reconnect, queue local ops |

### NFR3: Security
| ID | Requirement | Target |
|----|-------------|--------|
| NFR3.1 | No `unsafe` in application crates | Enforced by clippy |
| NFR3.2 | Plugin sandboxing (WASM capabilities) | Zero host escape |
| NFR3.3 | SSH key handling | OS keychain / ssh-agent only |
| NFR3.4 | API tokens (GitHub, Linear, Slack) | Encrypted at rest (SQLCipher or OS keychain) |
| NFR3.5 | Relay traffic encryption | TLS 1.3 + application-layer encryption |

### NFR4: Cross-Platform
| ID | Requirement | Target |
|----|-------------|--------|
| NFR4.1 | Tier 1: Windows 10+/11, macOS 13+, Linux (glibc 2.31+) | Full feature parity |
| NFR4.2 | Tier 2: FreeBSD, OpenBSD | Core features (no GPU browser) |
| NFR4.3 | Architecture: x86_64, aarch64 | Native binaries |

### NFR5: Developer Experience
| ID | Requirement | Target |
|----|-------------|--------|
| NFR5.1 | `cargo build --release` works out of the box | Yes |
| NFR5.2 | `cargo test` passes in CI | Yes |
| NFR5.3 | `cargo doc` generates complete docs | Yes |
| NFR5.4 | Clippy clean (deny warnings) | Yes |
| NFR5.5 | rustfmt consistent style | Yes |

---

## Out of Scope (v1.0)
- Collaborative multi-user editing (CRDT)
- AI model hosting (bring your own subscriptions only)
- Visual debugger integration (DAP) — basic support only
- Extension host for VS Code extensions (separate project)
- Enterprise SSO/SAML (configurable OIDC only)
- Custom GPU shaders for terminal (use GPUI built-in)

---

## Acceptance Criteria
All P0 requirements must be implemented, tested, and documented before v1.0 release. P1 requirements targeted for v1.1. P2/P3 are post-v1.0.