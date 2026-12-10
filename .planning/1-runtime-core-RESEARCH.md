# Phase 1: Runtime Core — Research Notes

## Overview
Phase 1 implements the `orca-runtime` daemon with IPC servers, worktree management (gix), SSH client (russh), SQLite persistence (sqlx), and configuration system. This is the backbone that all other phases depend on.

**Duration:** 4 weeks  
**Dependencies:** Phase 0 (Foundation) — COMPLETED

---

## Domain Research

### 1. Daemon Process Architecture (`orca-runtime`)

#### Tokio Runtime Configuration
- **Multi-threaded runtime** with worker threads = CPU cores
- **Structured concurrency** using `tokio::task::JoinSet` for managing child tasks
- **Graceful shutdown** via `tokio::signal::ctrl_c()` + custom shutdown signal
- **Runtime handle** stored globally for spawning from sync contexts

#### Signal Handling (Cross-Platform)
| Signal | Unix | Windows | Action |
|--------|------|---------|--------|
| SIGTERM | ✅ | ❌ | Graceful shutdown |
| SIGINT (Ctrl+C) | ✅ | ✅ | Graceful shutdown |
| SIGQUIT | ✅ | ❌ | Force shutdown (dump state) |
| CTRL_CLOSE_EVENT | ❌ | ✅ | Graceful shutdown |
| CTRL_SHUTDOWN_EVENT | ❌ | ✅ | Force shutdown |

**Implementation:** Use `tokio::signal::windows::ctrl_c()` for Windows, `tokio::signal::unix::signal()` for Unix. Consolidate into a `Shutdown` future that completes on any signal.

#### Process Model
```
orca-runtime (single process)
├── Tokio runtime
├── IPC Servers (3 listeners)
│   ├── Unix Socket (Linux/macOS) — /tmp/orca-<pid>.sock
│   ├── Named Pipe (Windows) — \\.\pipe\orca-<pid>
│   └── WebSocket (all) — 0.0.0.0:6768
├── Managers (stateful)
│   ├── WorktreeManager
│   ├── SessionManager
│   ├── TerminalManager
│   ├── AgentManager
│   └── SshConnectionPool
├── Persistence (sqlx + SQLite)
│   ├── Migrations (compile-time checked)
│   └── Connection pool (5-10 connections)
└── Config System
    ├── orca.yaml (repo root, project-level)
    └── ~/.config/orca/config.toml (user-level)
```

### 2. IPC Servers

#### Unix Socket (Linux/macOS)
- Path: `/tmp/orca-<uuid>.sock` or `$XDG_RUNTIME_DIR/orca-<uuid>.sock`
- Permissions: `0o600` (owner read/write only)
- Cleanup on shutdown (remove socket file)
- Use `tokio::net::UnixListener`

#### Named Pipe (Windows)
- Name: `\\.\pipe\orca-<uuid>`
- Security descriptor: DACL allowing only current user
- Use `tokio::net::windows::named_pipe::ServerOptions`
- Overlapped I/O for async

#### WebSocket Server (Port 6768)
- Library: `tokio-tungstenite` or `axum` with `tower-http` WebSocket support
- Bind to `0.0.0.0:6768` (configurable)
- TLS: Self-signed cert for local dev; production uses proper certs
- Protocol: JSON over WebSocket (same envelope as Unix/Named pipe)
- CORS: Allow localhost origins for browser-based clients

#### Transport Abstraction (from Phase 0)
Phase 0 already defined `Transport` and `Listener` traits in `orca-ipc`. Implement:
- `UnixSocketTransport` / `UnixSocketListener`
- `NamedPipeTransport` / `NamedPipeListener`
- `WebSocketTransport` / `WebSocketListener`

#### Request Handling Pipeline
```
Incoming Request
    │
    ▼
Decode (bincode/msgpack/JSON)
    │
    ▼
Validate (method exists, required fields)
    │
    ▼
Route to Handler (by namespace: worktree.*, terminal.*, etc.)
    │
    ▼
Execute (async, with timeout)
    │
    ▼
Encode Response
    │
    ▼
Send Response
```

#### Streaming Responses
For long-running operations (terminal output, agent logs, SSH tunnels):
- `Response::Stream` variant for chunked data
- Client subscribes via `Request` with `stream: true` flag
- Server pushes `Stream` envelopes until completion
- Cancellation via separate `Request` with `cancel_id`

### 3. Worktree Management (gix)

#### gix API Patterns
```rust
// Open repository
let repo = gix::Repository::discover(path)?;

// Create worktree
let wt = repo.worktree_add(&path, "branch-name", gix::worktree::add::Options::default())?;

// List worktrees
for wt in repo.worktrees()? {
    println!("{} -> {}", wt.path().display(), wt.branch_name()?);
}

// Delete worktree
repo.worktree_remove(&path, gix::worktree::remove::Options { force: true })?;

// Status
let status = repo.status(gix::status::Options::default())?;
```

#### Worktree Registry (SQLite)
| Table | Columns |
|-------|---------|
| `worktrees` | `id` (ULID), `repository_id`, `path`, `branch`, `base_branch`, `created_at`, `updated_at`, `status` |
| `repositories` | `id` (ULID), `path`, `url`, `discovered_at` |

#### Operations
- **Create**: `git worktree add <path> <branch> [<base>]` → register in SQLite
- **List**: Query SQLite, optionally filter by `repository_id`
- **Get**: Query by `id`, verify path exists
- **Delete**: `git worktree remove` → remove from SQLite (or mark deleted)
- **Switch**: `git switch` in worktree path
- **Prune**: `git worktree prune` → clean up SQLite orphans
- **Status**: `git status --porcelain` → parse into `WorktreeStatus`

#### Repository Discovery
- Scan configured root directories for `.git` directories
- Register each as `Repository` in SQLite
- Watch for changes (notify crate) — optional for v1

### 4. SSH Connection Pool (russh)

#### russh Architecture
```rust
// Client config
let config = russh::client::Config::default();
let config = Arc::new(config);

// Connect
let handle = russh::client::connect(config, addr, ClientHandler).await?;

// Execute command
let mut channel = handle.channel_open_session().await?;
channel.exec(true, "command").await?;

// Read output
let mut output = String::new();
while let Some(msg) = channel.wait().await {
    output.push_str(&String::from_utf8_lossy(&msg.data));
}
channel.close().await?;
```

#### Connection Pool Design
```rust
struct SshConnectionPool {
    connections: HashMap<ConnectionKey, PooledConnection>,
    config: Arc<russh::client::Config>,
    max_per_host: usize,
    idle_timeout: Duration,
}

struct ConnectionKey {
    host: String,
    port: u16,
    user: String,
    key_path: Option<PathBuf>,
}

struct PooledConnection {
    handle: russh::client::Handle<ClientHandler>,
    last_used: Instant,
    in_use: bool,
}
```

#### Features Required
- **Connection reuse**: Pool by `(host, port, user, key)`
- **Keepalive**: Send `SSH_MSG_GLOBAL_REQUEST` keepalive@openssh.com every 30s
- **Auto-reconnect**: On connection loss, transparently reconnect
- **Channel multiplexing**: Multiple exec/shell/tunnel over single connection
- **Authentication**: 
  - SSH agent (ssh-agent / pageant on Windows)
  - Private key files (Ed25519, RSA, ECDSA)
  - Password (interactive, not stored)
- **Known hosts**: Verify host keys, auto-add with confirmation

#### SSH Tunnels
- Local forward: `ssh -L local_port:remote_host:remote_port`
- Remote forward: `ssh -R remote_port:local_host:local_port`
- Dynamic (SOCKS): `ssh -D local_port`
- Manage as part of `PooledConnection` with channel tracking

### 5. SQLite Persistence (sqlx)

#### Schema Design
```sql
-- Repositories
CREATE TABLE repositories (
    id BLOB PRIMARY KEY,          -- 16-byte ULID
    path TEXT NOT NULL UNIQUE,
    url TEXT,
    discovered_at INTEGER NOT NULL  -- unix millis
);

-- Worktrees
CREATE TABLE worktrees (
    id BLOB PRIMARY KEY,
    repository_id BLOB NOT NULL REFERENCES repositories(id),
    path TEXT NOT NULL,
    branch TEXT NOT NULL,
    base_branch TEXT,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    status TEXT NOT NULL DEFAULT 'active'  -- active, deleted, stale
);

-- Sessions
CREATE TABLE sessions (
    id BLOB PRIMARY KEY,
    worktree_id BLOB NOT NULL REFERENCES worktrees(id),
    agent_id BLOB NOT NULL,
    terminal_id BLOB,
    state TEXT NOT NULL,  -- created, running, paused, completed, failed, terminated
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
);

-- Terminals
CREATE TABLE terminals (
    id BLOB PRIMARY KEY,
    session_id BLOB NOT NULL REFERENCES sessions(id),
    pty_type TEXT NOT NULL,  -- local, ssh
    size_rows INTEGER NOT NULL,
    size_cols INTEGER NOT NULL,
    created_at INTEGER NOT NULL
);

-- Agents
CREATE TABLE agents (
    id BLOB PRIMARY KEY,
    name TEXT NOT NULL UNIQUE,
    command TEXT NOT NULL,
    args TEXT NOT NULL,  -- JSON array
    env TEXT NOT NULL,   -- JSON object
    created_at INTEGER NOT NULL
);

-- Configuration
CREATE TABLE config (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL,  -- JSON
    scope TEXT NOT NULL,  -- user, project
    updated_at INTEGER NOT NULL
);

-- Metadata / Bootstrap
CREATE TABLE metadata (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL,
    updated_at INTEGER NOT NULL
);
```

#### sqlx Usage
- **Compile-time checks**: `sqlx::query!()` macros with `DATABASE_URL` at build time
- **Migrations**: `sqlx migrate add <name>` → `.sql` files in `migrations/`
- **Connection pool**: `sqlx::sqlite::SqlitePoolOptions::new().max_connections(10).connect(&url).await?`
- **Transactions**: Use `pool.begin().await?` for multi-table operations

#### Database Location
- Project: `<repo_root>/.orca/orca.db`
- User: `~/.config/orca/orca.db`
- Runtime: In-memory for ephemeral data, or project DB

### 6. Configuration System

#### Layered Config (Phase 0 foundation)
```rust
// orca.yaml (project root)
daemon:
  socket_path: "/tmp/orca.sock"
  named_pipe_name: "orca"
  websocket_port: 6768
  log_level: "info"

terminal:
  shell: "pwsh"  // Windows default
  font_size: 14
  scrollback_lines: 10000

agents:
  claude-code:
    command: "claude"
    args: ["--dangerously-skip-permissions"]
    env: {}

ssh:
  known_hosts: "~/.ssh/known_hosts"
  default_user: "git"
  keepalive_interval: 30

// ~/.config/orca/config.toml (user)
[daemon]
log_level = "debug"

[ui]
theme = "dark"
font_size = 13
```

#### Config Loading Priority
1. Defaults (hardcoded)
2. User config (`~/.config/orca/config.toml`)
3. Project config (`<repo>/orca.yaml`)
4. Environment variables (`ORCA_*`)
5. CLI flags (highest)

#### Hot Reload
- Watch config files with `notify` crate
- Broadcast `ConfigChanged` event via IPC
- Components re-read config on next operation

### 7. Structured Logging (tracing)

#### Setup
```rust
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter, fmt, json};

fn init_logging(config: &LoggingConfig) {
    let env_filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new(&config.level));

    let fmt_layer = fmt::layer()
        .with_target(true)
        .with_thread_ids(true)
        .with_file(true)
        .with_line_number(true);

    let json_layer = json::layer()
        .with_current_span(true)
        .with_span_list(true);

    tracing_subscriber::registry()
        .with(env_filter)
        .with(if config.json { json_layer.boxed() } else { fmt_layer.boxed() })
        .init();
}
```

#### Log Fields Standard
| Field | Description |
|-------|-------------|
| `method` | IPC method (worktree.create, etc.) |
| `request_id` | Correlation ID |
| `worktree_id` | Associated worktree |
| `session_id` | Associated session |
| `duration_ms` | Handler execution time |
| `error` | Error details if failed |

---

## Blockers & Open Questions

| ID | Question | Impact | Resolution Approach |
|----|----------|--------|---------------------|
| B1 | GPUI embedding strategy for wry — child HWND/NSView/GtkWidget management | High (Phase 4) | Prototype in Phase 1 spike; not blocking Phase 1 |
| B2 | Cross-platform installer strategy (cargo-dist vs custom) | Medium (Phase 13) | Defer; use `cargo build --release` for now |
| B3 | Plugin WASM component model vs core WASM | Medium (Phase 12) | Defer; Phase 1 doesn't need plugins |
| B4 | Terminal GPU renderer: port from Zed/Alacritty or build new? | High (Phase 2) | Research in Phase 1, decide before Phase 2 |
| B5 | wry GPUI embedding — native child window vs offscreen texture | High (Phase 4) | Spike early; wry handles platform differences |
| B6 | Mobile app: same repo (workspace) or separate? | Low (Phase 10) | Separate repo; shared types via `orca-mobile` crate |

---

## Key Technical Decisions (Locked In)

| Area | Decision | Rationale |
|------|----------|-----------|
| Daemon IPC | 3 transports: Unix socket, Named pipe, WebSocket | CLI, UI, Remote all need access |
| Serialization | bincode (primary), JSON (WebSocket/debug) | Performance + interop |
| Worktree Backend | gix (pure Rust) | Memory safety, no C deps |
| SSH Backend | russh (pure Rust, async) | Memory safety, async-native |
| Persistence | SQLite + sqlx | Compile-time query checks, ACID |
| Config | Layered: defaults → user → project → env → CLI | Flexibility, standard pattern |
| Logging | tracing + tracing-subscriber (JSON/file) | Structured, filterable, OpenTelemetry-ready |
| ID Generation | ULID (ulid crate) | Monotonic, sortable, 128-bit |

---

## Integration Points

### Phase 0 → Phase 1
- ✅ `orca-core` traits defined
- ✅ `orca-ipc` protocol + transport traits defined
- ✅ `orca-git` skeleton with gix
- ✅ `orca-ssh` skeleton with russh
- ✅ `orca-terminal` skeleton with portable-pty
- ✅ CI/CD pipeline
- ✅ Workspace builds

### Phase 1 → Phase 2 (Terminal & PTY)
- `TerminalManager` with PTY spawn/resize/read/write
- `TerminalBuffer` with VT parsing (vte crate)
- IPC methods: `terminal.*`

### Phase 1 → Phase 3 (Agent Orchestration)
- `AgentManager` with launch/stop/status
- `SessionManager` with create/attach/detach/logs
- IPC methods: `agent.*`, `session.*`

### Phase 1 → Phase 4 (GPUI Frontend)
- WebSocket IPC for UI↔daemon
- `orca-runtime.json` bootstrap metadata (PID, socket paths, WS port)
- System status/health endpoints

### Phase 1 → Phase 7 (Remote Execution)
- SSH connection pool
- WSL detection (separate crate or module)
- Remote worktree abstraction

### Phase 1 → Phase 8 (CLI)
- All IPC methods implemented
- `orca-cli` can talk to daemon via any transport

---

## Estimated Effort Breakdown

| Wave | Focus | Est. Days |
|------|-------|-----------|
| 1 | Daemon core: tokio runtime, graceful shutdown, signal handling | 3 |
| 2 | IPC servers: Unix socket, Named pipe, WebSocket | 4 |
| 3 | Worktree CRUD with gix + SQLite persistence | 4 |
| 4 | Repository registry (add, remove, list, discover) | 2 |
| 5 | SSH connection pool with russh | 4 |
| 6 | WSL detection and command translation | 2 |
| 7 | SQLite schema + sqlx migrations + compile-time checks | 3 |
| 8 | Configuration system (layered, hot reload) | 2 |
| 9 | Structured logging (tracing + JSON output) | 1 |
| 10 | Integration testing + verification | 3 |
| **Total** | | **28 days (~4 weeks)** |

---

## Verification Strategy

### Unit Tests (per crate)
- `orca-runtime`: Daemon lifecycle, manager operations, config loading
- `orca-git`: Worktree create/list/delete/switch/status (temp dirs)
- `orca-ssh`: Connection pool, exec, shell, tunnel (mock server or localhost)
- `orca-ipc`: Protocol round-trip, transport implementations

### Integration Tests
- Full daemon start → IPC request → response → shutdown
- Multi-client: CLI + UI (WebSocket) simultaneous
- Worktree lifecycle: create → list → status → switch → delete
- SSH: connect → exec → shell → tunnel → disconnect
- Config: layered loading, hot reload propagation
- Persistence: restart daemon → data intact

### Cross-Platform
- Linux: All features (Unix socket, forkpty, SSH)
- macOS: All features (Unix socket, forkpty, SSH)
- Windows: Named pipe, ConPTY, SSH (Windows OpenSSH)

### Performance Benchmarks
- Worktree create (10k files): <500ms
- Daemon startup: <2s
- IPC round-trip (local): <5ms
- SSH connect (localhost): <1s
- Memory (idle): <100MB

---

## Reference Links

- **gix (gitoxide)**: https://github.com/Byron/gitoxide
- **russh**: https://github.com/russh/russh
- **sqlx**: https://github.com/launchbadge/sqlx
- **tokio**: https://tokio.rs/
- **tokio-tungstenite**: https://github.com/snapview/tokio-tungstenite
- **portable-pty**: https://github.com/wez/portable-pty
- **tracing**: https://github.com/tokio-rs/tracing
- **notify (file watcher)**: https://github.com/notify-rs/notify
- **config crate**: https://github.com/mehcode/config-rs
- **ULID**: https://github.com/dylanhogg/ulid-rs