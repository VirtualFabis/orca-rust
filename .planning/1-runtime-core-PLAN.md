# Phase 1: Runtime Core — Execution Plan

## Overview
Implement the `orca-runtime` daemon with IPC servers, worktree management (gix), SSH client (russh), SQLite persistence (sqlx), and configuration system. This is the backbone that all other phases depend on.

**Duration:** 4 weeks  
**Dependencies:** Phase 0 (Foundation) — COMPLETED  
**Mode:** Standard (horizontal layers)

---

## Phase Deliverables (from ROADMAP.md)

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

## Task Breakdown

### Wave 1: Daemon Core (Days 1-3)
*Foundation: tokio runtime, structured concurrency, graceful shutdown*

#### Task 1.1: Tokio Runtime Setup
- [ ] Configure multi-threaded runtime in `Daemon::new()`
- [ ] Worker threads = `num_cpus::get()`
- [ ] Enable `tokio::time` and `tokio::signal`
- [ ] Store `RuntimeHandle` for spawning from sync contexts
- [ ] Add `tracing` subscriber initialization (JSON + pretty)

#### Task 1.2: Graceful Shutdown Framework
- [ ] Create `Shutdown` signal type (oneshot channel + broadcast)
- [ ] Implement `Daemon::shutdown()` — signal all tasks, wait for completion
- [ ] Register signal handlers:
  - Unix: `SIGTERM`, `SIGINT`, `SIGQUIT`
  - Windows: `CTRL_C_EVENT`, `CTRL_CLOSE_EVENT`, `CTRL_SHUTDOWN_EVENT`
- [ ] Timeout: force-kill after 30s if tasks don't complete
- [ ] Cleanup: remove socket files, close DB pool, flush logs

#### Task 1.3: Daemon Main Loop
- [ ] `Daemon::run()` — start all subsystems, wait for shutdown signal
- [ ] Subsystem startup order:
  1. Config system
  2. SQLite pool + migrations
  3. Managers (Worktree, Session, Terminal, Agent, SSH)
  4. IPC servers (Unix, Named Pipe, WebSocket)
  5. Write `orca-runtime.json` bootstrap metadata
- [ ] Health check endpoint (`system.health` IPC method)

#### Task 1.4: Bootstrap Metadata Writer
- [ ] Write `orca-runtime.json` to project `.orca/` and user config dir
- [ ] Schema:
  ```json
  {
    "pid": 12345,
    "started_at": "2026-12-10T12:00:00Z",
    "version": "0.1.0",
    "unix_socket": "/tmp/orca-abc123.sock",
    "named_pipe": "\\\\.\\pipe\\orca-abc123",
    "websocket_port": 6768,
    "database_path": "/path/to/.orca/orca.db"
  }
  ```
- [ ] Cleanup on shutdown

#### Task 1.5: Structured Logging
- [ ] `tracing_subscriber` with `EnvFilter` from config
- [ ] JSON formatter for production, pretty for development
- [ ] Standard fields: `method`, `request_id`, `worktree_id`, `session_id`, `duration_ms`
- [ ] Log to stdout (container-friendly) + optional file rotation

---

### Wave 2: IPC Servers (Days 4-7)
*Implement all three transports using Phase 0 transport traits*

#### Task 2.1: Unix Socket Listener (Linux/macOS)
- [ ] Implement `UnixSocketListener` + `UnixSocketTransport` in `orca-ipc`
- [ ] Socket path: `$XDG_RUNTIME_DIR/orca-<uuid>.sock` or `/tmp/orca-<uuid>.sock`
- [ ] Permissions: `0o600`
- [ ] Cleanup on bind failure and shutdown
- [ ] Length-prefixed framing (4-byte big-endian)

#### Task 2.2: Named Pipe Listener (Windows)
- [ ] Implement `NamedPipeListener` + `NamedPipeTransport` in `orca-ipc`
- [ ] Pipe name: `\\.\pipe\orca-<uuid>`
- [ ] Security descriptor: DACL for current user only
- [ ] Overlapped I/O via `tokio::net::windows::named_pipe`
- [ ] Same framing as Unix socket

#### Task 2.3: WebSocket Server (All Platforms)
- [ ] Implement `WebSocketListener` + `WebSocketTransport` in `orca-ipc`
- [ ] Library: `tokio-tungstenite` or `axum` + `tower-http` WebSocket
- [ ] Bind: `0.0.0.0:6768` (configurable)
- [ ] Protocol: JSON envelopes (same `Request`/`Response` as binary)
- [ ] CORS: Allow `http://localhost:*`, `http://127.0.0.1:*`
- [ ] Ping/pong keepalive (30s interval)

#### Task 2.4: Request Handling Pipeline
- [ ] Implement `RequestRouter` in `orca-runtime`
- [ ] Decode → Validate → Route → Execute → Encode → Send
- [ ] Handler registration by namespace: `worktree.*`, `terminal.*`, etc.
- [ ] Timeout per request (default 30s, configurable)
- [ ] Streaming support: `Response::Stream` for terminal output, logs

#### Task 2.5: IPC Method Handlers (Skeleton)
- [ ] Register all method handlers from `orca-ipc::all_methods()`
- [ ] Each handler: `async fn handle_xxx(&self, req: Request) -> Response`
- [ ] Return `Response::Error` for not-yet-implemented
- [ ] Unit tests for each namespace routing

---

### Wave 3: Worktree Management (Days 8-11)
*Full CRUD with gix + SQLite persistence*

#### Task 3.1: SQLite Schema & Migrations
- [ ] Create `migrations/` directory in `orca-runtime`
- [ ] Migration 001: `repositories`, `worktrees` tables
- [ ] Migration 002: `sessions`, `terminals`, `agents` tables
- [ ] Migration 003: `config`, `metadata` tables
- [ ] Indexes on foreign keys and common query columns
- [ ] `sqlx::migrate!()` in `Daemon::run()` startup

#### Task 3.2: Repository Registry
- [ ] `RepositoryManager` struct in `orca-runtime`
- [ ] `add(path: &Path) -> Result<RepositoryId>` — open with gix, store in DB
- [ ] `remove(id: RepositoryId, force: bool) -> Result<>` — delete from DB, optionally delete worktrees
- [ ] `list() -> Result<Vec<Repository>>` — query DB
- [ ] `discover(root: &Path) -> Result<Vec<RepositoryId>>` — scan for `.git` dirs, auto-add
- [ ] `get(id: RepositoryId) -> Result<Repository>` — query DB + verify path exists

#### Task 3.3: Worktree CRUD
- [ ] `WorktreeManager::create(repo_id, branch, base) -> Result<WorktreeId>`
  - gix: `repo.worktree_add()`
  - Store in SQLite with `status = 'active'`
  - Return `WorktreeId`
- [ ] `WorktreeManager::list(repo_id: Option<RepositoryId>) -> Result<Vec<Worktree>>`
  - Query SQLite, filter by `repo_id` if provided
  - Verify paths exist, mark stale if not
- [ ] `WorktreeManager::get(id: WorktreeId) -> Result<Worktree>`
  - Query SQLite + gix verification
- [ ] `WorktreeManager::delete(id: WorktreeId, force: bool) -> Result<>`
  - gix: `repo.worktree_remove()` with force
  - Update SQLite: `status = 'deleted'` (soft delete) or remove row
- [ ] `WorktreeManager::switch(id: WorktreeId, branch: &str) -> Result<>`
  - gix: `repo.switch()` in worktree path
  - Update SQLite `branch` column
- [ ] `WorktreeManager::status(id: WorktreeId) -> Result<WorktreeStatus>`
  - gix: `repo.status()` → parse into `WorktreeStatus`
- [ ] `WorktreeManager::prune(repo_id: RepositoryId) -> Result<usize>`
  - gix: `repo.worktree_prune()`
  - Clean up SQLite orphans, return count

#### Task 3.4: IPC Handlers for Worktree
- [ ] Implement all `worktree.*` IPC handlers
- [ ] Map `Request::WorktreeCreate` → `WorktreeManager::create()`
- [ ] Response types: `WorktreeId`, `Vec<Worktree>`, `Worktree`, `WorktreeStatus`, `usize`

---

### Wave 4: Session & Terminal Management (Days 12-14)
*Core session lifecycle + PTY integration*

#### Task 4.1: Session Manager
- [ ] `SessionManager` with SQLite persistence
- [ ] `create(worktree_id, agent_id) -> Result<SessionId>`
  - Create session row in DB
  - Return `SessionId`
- [ ] `attach(id) -> Result<>`, `detach(id) -> Result<>`
  - Update `state` in DB
- [ ] `logs(id, follow) -> Result<Vec<String>>`
  - Read from terminal buffer or file
- [ ] `list(worktree_id: Option<WorktreeId>) -> Result<Vec<Session>>`
  - Query DB with optional filter

#### Task 4.2: Terminal Manager (PTY Integration)
- [ ] `TerminalManager` using `orca-terminal::PtyManager`
- [ ] `create(session_id, size) -> Result<TerminalId>`
  - Spawn PTY via `PtyManager::spawn()`
  - Create `TerminalBuffer` for scrollback
  - Store in DB
- [ ] `resize(id, size) -> Result<>`
  - PTY resize + buffer resize
- [ ] `write(id, data) -> Result<>`
  - Forward to PTY master
- [ ] `read(id) -> Result<Vec<u8>>`
  - Read from PTY master → buffer → return
- [ ] `kill(id) -> Result<>`
  - Kill child process, cleanup

#### Task 4.3: IPC Handlers for Terminal & Session
- [ ] Implement `terminal.*` and `session.*` handlers
- [ ] Streaming: `terminal.read` with `follow=true` → `Response::Stream` chunks

---

### Wave 5: SSH Connection Pool (Days 15-18)
*russh-based pool with keepalive, multiplexing, tunnels*

#### Task 5.1: SSH Client Wrapper
- [ ] Complete `orca-ssh::SshClient` with full russh integration
- [ ] `connect(host, port, user, key_path) -> Result<ConnectionId>`
  - Support SSH agent, key files, password (prompt)
  - Verify known hosts
- [ ] `exec(connection_id, command) -> Result<String>`
  - Open channel, exec, collect output
- [ ] `shell(connection_id) -> Result<TerminalId>`
  - Open channel, request PTY, bridge to `TerminalManager`
- [ ] `tunnel(connection_id, local_port, remote_host, remote_port) -> Result<()>`
  - Direct-tcpip channel forwarding

#### Task 5.2: Connection Pool
- [ ] `SshConnectionPool` in `orca-runtime`
- [ ] Key: `(host, port, user, key_fingerprint)`
- [ ] Max connections per host (default: 5)
- [ ] Idle timeout (default: 5 min)
- [ ] Keepalive: `keepalive@openssh.com` every 30s
- [ ] Auto-reconnect on failure (exponential backoff)

#### Task 5.3: SSH IPC Handlers
- [ ] Implement `ssh.connect`, `ssh.exec`, `ssh.shell`, `ssh.tunnel`, `ssh.disconnect`
- [ ] Session tracking for tunnels (cleanup on disconnect)

---

### Wave 6: WSL Integration (Days 19-20)
*Windows-only: WSL detection and command translation*

#### Task 6.1: WSL Detection
- [ ] `wsl::detect() -> Option<WslInfo>`
  - `wsl.exe --list --verbose` parsing
  - Default distro detection
  - Version (WSL 1 vs 2)

#### Task 6.2: Path Translation
- [ ] `wsl::to_wsl_path(windows_path) -> PathBuf`
  - `/mnt/c/...` conversion
- [ ] `wsl::to_windows_path(wsl_path) -> PathBuf`
  - Reverse conversion
- [ ] Handle network paths (`\\wsl$\...`)

#### Task 6.3: WSL Command Execution
- [ ] `wsl::exec(distro, command, args) -> Result<Output>`
  - `wsl.exe -d <distro> -- <command> <args>`
- [ ] `wsl::spawn_pty(distro, command, args) -> Result<PtyHandle>`
  - PTY via `wsl.exe` (ConPTY on Windows side)

---

### Wave 7: Configuration System (Days 21-22)
*Layered config with hot reload*

#### Task 7.1: Config Loading
- [ ] `Config::load()` using `config` crate
- [ ] Sources (priority order):
  1. Defaults
  2. `~/.config/orca/config.toml` (user)
  3. `<repo>/orca.yaml` (project)
  4. Environment variables (`ORCA_*`)
  5. CLI args (handled by `orca-cli`)
- [ ] Validation: required fields, type checking

#### Task 7.2: Config Schema
- [ ] Define all config sections in `orca-core::Config`:
  - `daemon`: socket, pipe, ws_port, log_level
  - `terminal`: shell, font_size, scrollback
  - `agents`: per-agent command/args/env
  - `ssh`: known_hosts, default_user, keepalive
  - `ui`: theme, font_size (for UI phase)
  - `plugins`: enabled, paths (for plugins phase)

#### Task 7.3: Hot Reload
- [ ] `notify` crate watch on config files
- [ ] `ConfigChanged` event broadcast via IPC (`system.config`)
- [ ] Components subscribe and re-read on next operation

---

### Wave 8: Integration & Verification (Days 23-28)
*End-to-end testing, cross-platform, performance*

#### Task 8.1: Unit Tests
- [ ] `orca-runtime`: Daemon lifecycle, shutdown, config, managers
- [ ] `orca-git`: Worktree CRUD (temp dirs), status parsing
- [ ] `orca-ssh`: Connection pool, exec, shell, tunnel (localhost SSH)
- [ ] `orca-ipc`: Protocol round-trip, all three transports

#### Task 8.2: Integration Tests (`orca-integration`)
- [ ] Full daemon start → IPC request → response → shutdown
- [ ] Multi-client: CLI (Unix/Named pipe) + UI (WebSocket) simultaneous
- [ ] Worktree lifecycle: create → list → status → switch → delete → prune
- [ ] SSH: connect → exec → shell → tunnel → disconnect
- [ ] Config: layered loading, hot reload propagation
- [ ] Persistence: restart daemon → data intact

#### Task 8.3: Cross-Platform Verification
- [ ] Linux: All features (Unix socket, forkpty, SSH)
- [ ] macOS: All features (Unix socket, forkpty, SSH)
- [ ] Windows: Named pipe, ConPTY, SSH (Windows OpenSSH)
- [ ] CI matrix: ubuntu-latest, macos-latest, windows-latest

#### Task 8.4: Performance Benchmarks
- [ ] Worktree create (10k files): <500ms
- [ ] Daemon startup: <2s
- [ ] IPC round-trip (local): <5ms
- [ ] SSH connect (localhost): <1s
- [ ] Memory (idle): <100MB

#### Task 8.5: Phase Completion Checklist
- [ ] All ROADMAP.md deliverables checked off
- [ ] `STATE.md` updated with Phase 1 completion
- [ ] All tests pass (`cargo test --workspace`)
- [ ] Clippy clean (`cargo clippy --workspace -- -D warnings`)
- [ ] Format check (`cargo fmt --all -- --check`)
- [ ] Security audit (`cargo audit`)
- [ ] Docs build (`cargo doc --workspace --no-deps`)
- [ ] Commit all changes with conventional commit message
- [ ] Tag `v0.2.0-runtime-core`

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
| CI passes | GitHub Actions (Linux/macOS/Windows) | All green |
| Daemon starts | `cargo run --bin orca-runtime` | Runs, writes metadata |
| IPC works | `orca-cli worktree list` (via socket) | Returns JSON |
| WebSocket works | `websocat ws://localhost:6768` | Connects, responds |

---

## Dependencies Between Waves

```
Wave 1 (Daemon Core)
    │
    ├──→ Wave 2 (IPC Servers) ──→ Wave 3 (Worktree) ──→ Wave 4 (Session/Terminal)
    │         │                        │                      │
    │         │                        └──────→ Wave 5 (SSH) ──┘
    │         │                        │
    │         └────────────────────────┘
    │
    ├──→ Wave 6 (WSL) ──────────────────┘
    │
    ├──→ Wave 7 (Config) ───────────────┘
    │
    └──→ Wave 8 (Integration) ◄─────────┘
           (depends on all above)
```

---

## Risk Mitigation

| Risk | Likelihood | Impact | Mitigation |
|------|------------|--------|------------|
| gix API changes | Low | Medium | Pin gix version; test with `cargo update -p gix --dry-run` |
| russh complexity | Medium | High | Start simple (connect/exec), add pool/tunnels incrementally |
| Windows named pipe issues | Medium | Medium | Test early on Windows CI; use `tokio` named pipe abstraction |
| sqlx compile-time checks fail in CI | Medium | Medium | Set `DATABASE_URL` in CI; use `sqlx prepare` |
| Cross-platform signal handling | Medium | Medium | Abstract behind `Shutdown` trait; test on all 3 OSes |
| WebSocket + binary protocol mismatch | Low | High | Shared `Request`/`Response` types; integration test both |
| Scope creep (adding Phase 2 features) | High | Medium | Strictly follow ROADMAP.md; defer terminal rendering to Phase 2 |

---

## Next Phase Preparation

Upon completion, Phase 2 (Terminal & PTY) will need:
- `TerminalManager` with PTY spawn/resize/read/write/kill
- `TerminalBuffer` with VT parsing (vte crate)
- GPU renderer integration points (for GPUI)
- IPC methods: `terminal.*` fully implemented
- Session↔Terminal binding for agent output streaming