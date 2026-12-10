# ROADMAP.md — Orca Rust Rewrite Phases

## Phase Overview

| Phase | Name | Focus | Est. Duration | Dependencies |
|-------|------|-------|---------------|--------------|
| 0 | **Foundation** | Workspace setup, core types, CI/CD | 2 weeks | — |
| 1 | **Runtime Core** | Daemon, IPC, worktree/git/ssh/terminal primitives | 4 weeks | Phase 0 |
| 2 | **Terminal & PTY** | GPU terminal emulator, shell integration | 3 weeks | Phase 1 |
| 3 | **Agent Orchestration** | Agent launcher, chat UI, coordinator/worker | 4 weeks | Phase 1, 2 |
| 4 | **GPUI Frontend** | Main window, panes, tabs, settings, quick open | 4 weeks | Phase 1, 2 |
| 5 | **Editor & Diff** | Tree-sitter editor, LSP, diff view, annotations | 4 weeks | Phase 4 |
| 6 | **Embedded Browser** | wry integration, Design Mode, automation | 3 weeks | Phase 4 |
| 7 | **Remote Execution** | SSH, WSL, cloud VMs, self-hosted server pairing | 3 weeks | Phase 1 |
| 8 | **CLI** | Full `orca` command surface, headless serve | 2 weeks | Phase 1 |
| 9 | **Git & Review** | Diff annotations, PR/commit drafting, GitHub/Linear | 3 weeks | Phase 5 |
| 10 | **Mobile & Relay** | Pairing, push notifications, cloud relay | 3 weeks | Phase 1, 8 |
| 11 | **Bots Platform** | Triggers, memory, security, dashboard | 3 weeks | Phase 1, 10 |
| 12 | **Plugin System** | WASM runtime, host API, registry, SDKs | 4 weeks | Phase 4 |
| 13 | **Polish & Harden** | Performance, cross-platform, docs, installers | 3 weeks | All prior |

**Total: ~46 weeks (~11 months)**

---

## Phase 0: Foundation (2 weeks)

### Goals
- Cargo workspace with all crates
- CI/CD pipeline (GitHub Actions)
- Core error/types/traits
- Development environment docs

### Deliverables
- [ ] `Cargo.toml` workspace with 15+ crates
- [ ] `orca-core`: `Error`, `Result`, `Id` types, traits (`Worktree`, `Session`, `Terminal`, `Agent`)
- [ ] `orca-ipc`: Protocol definitions, serialization (bincode/msgpack), transport traits
- [ ] GitHub Actions: `cargo check`, `cargo test`, `cargo clippy`, `cargo fmt`, `cargo audit`
- [ ] `rust-toolchain.toml` (stable + components)
- [ ] `justfile` / `Makefile` for common tasks
- [ ] `DEVELOPMENT.md` with setup instructions
- [ ] Pre-commit hooks (lefthook)

### Crates Created
```
orca-core, orca-ipc, orca-git, orca-ssh, orca-terminal, orca-browser,
orca-runtime, orca-cli, orca-ui, orca-plugins, orca-bots, orca-cloud,
orca-mobile, orca-integration
```

---

## Phase 1: Runtime Core (4 weeks)

### Goals
- Daemon process (`orca-runtime`) with IPC servers
- Worktree management (gix)
- SSH client (russh)
- SQLite persistence (sqlx)
- Configuration system

### Deliverables
- [ ] `orca-runtime` binary: tokio runtime, graceful shutdown, signal handling
- [ ] Unix socket (Linux/macOS) + Named pipe (Windows) listeners
- [ ] WebSocket server (port 6768) for remote/cli
- [ ] `orca-runtime.json` bootstrap metadata writer
- [ ] Worktree CRUD: create, list, delete, switch, prune (gix)
- [ ] Repository registry (add, remove, list, discover)
- [ ] SSH connection pool (russh): connect, exec, shell, tunnel, keepalive
- [ ] WSL detection and command translation
- [ ] SQLite schema: worktrees, sessions, terminals, agents, config, metadata
- [ ] sqlx migrations + compile-time query checks
- [ ] Configuration: `orca.yaml` (repo root) + `~/.config/orca/config.toml` (user)
- [ ] Structured logging (tracing + tracing-subscriber + JSON output)

### IPC Methods Implemented
```
worktree.*    terminal.*    agent.*    session.*    git.*    ssh.*    system.*
```

---

## Phase 2: Terminal & PTY (3 weeks)

### Goals
- PTY management (portable-pty)
- Terminal emulator widget for GPUI
- Shell integration (OSC 133, prompt tracking)

### Deliverables
- [ ] `orca-terminal` crate: `PtyManager` (spawn, resize, read, write, kill)
- [ ] Cross-platform PTY: ConPTY (Windows), forkpty (Unix)
- [ ] Terminal buffer: grid (rows×cols), scrollback ring buffer
- [ ] VT parser: `vte` crate for escape sequence handling
- [ ] GPU renderer for GPUI: glyph atlas, damage tracking, 60fps
- [ ] Ligature support (HarfBuzz via cosy-text)
- [ ] Unicode/emoji rendering (fallback fonts)
- [ ] Shell integration: OSC 133 (prompt start/end), OSC 7 (cwd), OSC 8 (hyperlinks)
- [ ] Terminal image protocol: sixel, kitty graphics, iTerm2 inline images
- [ ] Scrollback persistence (SQLite blob or separate file)
- [ ] Copy/paste, selection, search in terminal
- [ ] Terminal tests: vt100 compliance, resize, scrollback

---

## Phase 3: Agent Orchestration (4 weeks)

### Goals
- Agent launcher (27+ agents)
- Native Chat UI (GPUI)
- Coordinator/Worker orchestration engine
- Agent status detection

### Deliverables
- [ ] Agent registry: built-in configs for Claude Code, Codex, Cursor, Gemini, Grok, OpenCode, etc.
- [ ] Agent launcher: spawn in worktree PTY, inject env, setup hooks
- [ ] Chat UI component: message list, streaming markdown, code blocks, copy button
- [ ] Chat↔Terminal switch: preserve scrollback, input history
- [ ] Coordinator agent: receives task → splits → spawns workers → aggregates results
- [ ] Worker supervision: health checks, restart policy, result collection
- [ ] Agent status detection: OSC title parsing, hook scripts (Claude Code status line)
- [ ] Desktop notifications (native: Windows Toast, macOS NSUserNotification, Linux libnotify)
- [ ] Sound notifications (configurable)
- [ ] Account switcher per agent: detect auth, switch, track usage/rate limits
- [ ] Custom agent definition schema (JSON)

### IPC Methods Added
```
agent.launch, agent.list, agent.stop, agent.status, agent.accounts
session.create, session.attach, session.detach, session.logs
```

---

## Phase 4: GPUI Frontend (4 weeks)

### Goals
- Main application window
- Pane/tab/split system
- Workspace sidebar, quick open, command palette
- Settings UI

### Deliverables
- [ ] `orca-ui` binary: GPUI `Application` entry point
- [ ] Main window: titlebar (custom), menu bar (macOS), toolbar
- [ ] Split pane system: `Split` component (horizontal/vertical, nested, drag handles)
- [ ] Tab system: `TabBar` per pane, drag-drop reorder, move between panes
- [ ] Workspace sidebar: repo tree, worktree list, agent sessions, git status
- [ ] Quick Open (Cmd+P): fuzzy search worktrees, files, commands, agents
- [ ] Command Palette (Cmd+Shift+P): all actions, searchable
- [ ] Settings UI: tabs (General, Terminal, Editor, Agents, Git, SSH, Plugins, Advanced)
- [ ] Theme system: light/dark, token colors, custom theme JSON
- [ ] Keybinding system: JSON keymap, VS Code compatible, recorder UI
- [ ] Window state persistence (size, position, pane layout, active tabs)
- [ ] Multi-window support (popout panes, new windows)
- [ ] Dock/panel system (bottom: terminal, problems, output; right: review, browser)

---

## Phase 5: Editor & Diff (4 weeks)

### Goals
- Code editor with Tree-sitter + LSP
- Diff view with inline annotations
- Git integration in editor

### Deliverables
- [ ] Editor component: `Editor` widget (GPUI)
- [ ] Tree-sitter integration: `tree-sitter` crate, language grammars
- [ ] Syntax highlighting, bracket matching, auto-indent
- [ ] LSP client: `lsp-types` + custom transport (stdio/TCP)
- [ ] Completion, hover, goto definition, references, rename, code actions
- [ ] Diagnostics (inline, panel, gutter markers)
- [ ] Multi-cursor, block selection
- [ ] Minimap, breadcrumbs, symbol outline
- [ ] Diff view: unified/split, syntax highlighted, line/word-level
- [ ] Inline diff annotations: click gutter → comment thread
- [ ] Comment thread UI: resolve, reply, send to agent
- [ ] Git blame overlay, history view
- [ ] Editor-terminal split (terminal below editor)

---

## Phase 6: Embedded Browser (3 weeks)

### Goals
- wry integration (WebView2 on Windows, WKWebView on macOS, WebKitGTK on Linux)
- Embed as child window/view inside GPUI when browser panel active
- Design Mode (element inspection)
- Browser automation API

### Deliverables
- [ ] `orca-browser` crate: wry wrapper with GPUI integration
- [ ] Windows: `wry` + `webview2` (WebView2 SDK, Evergreen)
- [ ] macOS: `wry` + `webkit2gtk` or direct WKWebView via `wry`
- [ ] Linux: `wry` + `webkit2gtk` (WebKitGTK 4.1+)
- [ ] GPUI embedding: create native child window/view per browser pane, manage lifecycle (show/hide/destroy on pane switch)
- [ ] Browser pane widget: navigation bar, devtools toggle, URL bar
- [ ] Design Mode: content script injection via `eval`, element picker, HTML/CSS/selector extraction, screenshot via `webview.print_to_pdf` or canvas capture
- [ ] Browser automation: wry's `eval` + custom message channel for CDP-like commands (navigate, click, fill, evaluate, wait, screenshot)
- [ ] Rich previews: PDF.js, Mermaid, images, Markdown rendered in webview
- [ ] Console/network inspection: `webview.open_devtools()` or custom devtools frontend
- [ ] Cookie/storage management per profile (wry supports custom data directories)

---

## Phase 7: Remote Execution (3 weeks)

### Goals
- SSH worktrees (full feature parity)
- WSL integration
- Cloud VM worktrees
- Self-hosted server pairing

### Deliverables
- [ ] SSH worktree: mount remote repo via SSH, local git operations sync
- [ ] SSH terminal: direct PTY over SSH channel
- [ ] SSH file editing: remote file → local editor → sync on save
- [ ] WSL worktree: `wsl.exe -d <distro>` integration, path translation
- [ ] Cloud VM provider abstraction: AWS (EC2), GCP (Compute), Azure (VM), DigitalOcean
- [ ] VM lifecycle: create, start, stop, terminate, snapshot
- [ ] Per-worktree VM: auto-provision on worktree create
- [ ] Self-hosted Orca Server: pairing flow, WebSocket tunnel, auth
- [ ] Port forwarding manager: local↔remote, persistent tunnels

---

## Phase 8: CLI (2 weeks)

### Goals
- Complete `orca` command surface
- Headless `orca serve`
- Machine-readable JSON output

### Deliverables
- [ ] `orca-cli` binary using `clap` derive API
- [ ] All command groups: `worktree`, `terminal`, `agent`, `session`, `git`, `ssh`, `browser`, `plugin`, `config`, `status`, `serve`
- [ ] Global flags: `--json`, `--config`, `--environment`, `--pairing-code`, `--help`
- [ ] Shell completions generation (bash, zsh, fish, pwsh)
- [ ] `orca serve`: headless daemon, writes `orca-runtime.json`, health endpoint
- [ ] `orca status --json`: `app.running`, `runtime.reachable`, `graph.state`
- [ ] Config commands: `get`, `set`, `edit` (opens `$EDITOR`)
- [ ] Plugin commands: `install`, `list`, `remove`, `dev`, `publish`

---

## Phase 9: Git & Review (3 weeks)

### Goals
- Advanced diff annotations
- PR/Commit drafting
- GitHub/Linear native integration

### Deliverables
- [ ] Diff annotation persistence (SQLite)
- [ ] Review rail UI: file list, comment threads, filter by status
- [ ] Send review to agent: structured format (file, line, comment, suggestion)
- [ ] AI-assisted commit message: analyze diff → generate conventional commit
- [ ] PR creation: base/head selection, draft PR, reviewers, labels
- [ ] GitHub integration: OAuth/App auth, repo/list, PR fetch, review comments
- [ ] Linear integration: OAuth, issue list, create branch from issue
- [ ] Git log graph visualization
- [ ] Stash management, rebase helper, conflict resolution UI

---

## Phase 10: Mobile & Relay (3 weeks)

### Goals
- Mobile pairing
- Push notifications
- Cloud relay server

### Deliverables
- [ ] Cloud relay server (`orca-cloud`): WebSocket proxy, auth, room-based routing
- [ ] Push gateway: FCM (Android), APNs (iOS), web push
- [ ] Pairing protocol: QR code (desktop) → scan (mobile) → WebSocket handshake
- [ ] Mobile app (React Native/Expo): `orca-mobile` separate repo
- [ ] Mobile UI: worktree list, agent chat, terminal view, diff review, notifications
- [ ] Offline queue: cache actions, sync on reconnect
- [ ] End-to-end encryption: Double Ratchet (Signal protocol) for relay traffic
- [ ] Self-hosted relay: Docker Compose, config, TLS certs

---

## Phase 11: Bots Platform (3 weeks)

### Goals
- Slack/Linear/GitHub triggers
- Bot memory (Markdown)
- Security review queue

### Deliverables
- [ ] Bot runner: spawns agent in worktree on trigger
- [ ] Slack bot: Bolt framework, mention/DM/slash command handlers
- [ ] Linear bot: webhook handlers (issue created, updated, comment)
- [ ] GitHub bot: webhook handlers (PR opened, check failed, issue comment, release)
- [ ] Scheduler: cron expressions, webhook endpoints
- [ ] Bot memory: `SOUL.md` (instructions), `MEMORY.md` (context) in bot workspace
- [ ] Security model: bot proposes → user reviews → approve/deny → execute
- [ ] Bot dashboard: status, logs, history, manual trigger
- [ ] Bot configuration: per-repo, per-trigger, secrets management

---

## Phase 12: Plugin System (4 weeks)

### Goals
- WASM plugin runtime
- Host API (WIT)
- Registry and SDKs

### Deliverables
- [ ] `orca-plugins` crate: wasmtime component model integration
- [ ] Plugin manifest parser (`plugin.toml`)
- [ ] Capability manager: grant/deny at install, runtime enforcement
- [ ] Host WIT definitions: `ui`, `terminal`, `workspace`, `git`, `agent`, `browser`
- [ ] Plugin lifecycle: install → load → activate → deactivate → unload
- [ ] Hot reload: watch `.wasm`, re-instantiate, preserve state
- [ ] Registry index: GitHub-based (JSON index + releases)
- [ ] Rust SDK: `orca-plugin-sdk` with derive macros for contributions
- [ ] TypeScript SDK: `@orca/plugin` + `wasm-pack` template
- [ ] Example plugins: theme, language, panel, command
- [ ] Plugin sandbox: memory limits, fuel (execution time), filesystem scopes

---

## Phase 13: Polish & Harden (3 weeks)

### Goals
- Performance optimization
- Cross-platform testing
- Documentation
- Installers/packaging

### Deliverables
- [ ] Profile-guided optimization (PGO)
- [ ] Memory profiling (valgrind, instruments, heaptrack)
- [ ] Startup time optimization (lazy loading, parallel init)
- [ ] Windows: MSIX installer, winget manifest
- [ ] macOS: .dmg, Homebrew formula, notarization
- [ ] Linux: AppImage, Flatpak, .deb, .rpm, AUR
- [ ] Auto-update framework (built-in)
- [ ] User documentation (mdBook → GitHub Pages)
- [ ] Developer documentation (architecture, plugin development, contributing)
- [ ] Accessibility audit (screen readers, keyboard nav, contrast)
- [ ] Security audit (dependency audit, fuzzing IPC, penetration test)
- [ ] Load testing: 50 parallel agents, 100 terminals
- [ ] Dogfooding: team uses daily for 2 weeks

---

## Milestones

| Milestone | Target Date | Criteria |
|-----------|-------------|----------|
| M0: Foundation Ready | Week 2 | Workspace builds, CI green |
| M1: Runtime Core | Week 6 | Daemon manages worktrees, SSH, IPC |
| M2: Terminal Works | Week 9 | GPU terminal renders, scrollback persists |
| M3: Agents Run | Week 13 | Claude Code + Codex launch in worktrees |
| M4: UI Usable | Week 17 | Panes, tabs, sidebar, quick open functional |
| M5: Editor + Diff | Week 21 | Edit code, view diffs, annotate |
| M6: Browser Works | Week 25 | Design Mode, automation functional |
| M7: Remote Works | Week 28 | SSH/WSL/Cloud worktrees operational |
| M8: CLI Complete | Week 30 | All commands work, headless serve |
| M9: Review Flow | Week 33 | Annotate diffs, create PRs, GitHub/Linear |
| M10: Mobile Connected | Week 36 | Pair, notify, chat from phone |
| M11: Bots Active | Week 39 | Slack/Linear/GitHub triggers execute |
| M12: Plugins Load | Week 43 | WASM plugins install, contribute UI |
| M13: v1.0 Release | Week 46 | All P0 done, installers, docs, dogfooded |

---

## Risk Mitigation

| Risk | Likelihood | Impact | Mitigation |
|------|------------|--------|------------|
| GPUI instability (pre-1.0) | High | High | Pin GPUI version, vendor fork if needed, contribute fixes upstream |
| wry GPUI embedding complexity | Medium | High | Prototype child window embedding early; wry handles platform differences |
| WASM plugin performance | Medium | Medium | Benchmark early; allow native plugins for terminal/editor if needed |
| Cross-platform terminal | Medium | High | Abstract PTY behind trait; test on all 3 platforms continuously |
| Scope creep | High | Medium | Strict P0/P1/P2 prioritization; defer P2/P3 to post-v1.0 |
| Single-developer bus factor | Medium | High | Document architecture decisions; write comprehensive docs |