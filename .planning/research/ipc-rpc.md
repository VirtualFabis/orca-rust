# Research: IPC/RPC Architecture

## Requirements
- CLI (`orca` command) ↔ Daemon (`orca-runtime`) communication
- UI Frontend (`orca-ui`) ↔ Daemon communication (in-process or IPC)
- Mobile/Remote ↔ Daemon via WebSocket relay
- Agent processes ↔ Daemon (PTY, stdio)
- Plugin processes ↔ Daemon (sandboxed)

## Chosen Approach: Custom tokio + serde + Unix socket/named pipe

### Why Not gRPC/tonic?
- Heavier (HTTP/2, protobuf, codegen)
- Overkill for local IPC
- Adds build complexity (prost, tonic-build)

### Why Not tarpc?
- Good for internal services
- But less flexible for multi-language (mobile, CLI)
- Custom gives full control over wire format

### Why Not Cap'n Proto?
- Zero-copy is nice but steep learning curve
- Schema evolution complexity
- serde + bincode/msgpack is simpler

## Wire Protocol Design

### Transport Layer
```
┌─────────────────────────────────────────────────────────────────┐
│                      Transport Abstraction                       │
├─────────────────────────────────────────────────────────────────┤
│  Unix Stream (Linux/macOS)  │  Named Pipe (Windows)  │  WS    │
│  /tmp/orca-runtime.sock     │  \\.\pipe\orca-runtime  │  :6768 │
└─────────────────────────────────────────────────────────────────┘
```

### Frame Format (Length-Prefixed)
```
[4 bytes: length (LE u32)][N bytes: bincode/msgpack payload]
```

### Message Envelope
```rust
#[derive(Serialize, Deserialize)]
pub struct Envelope {
    pub id: u64,                    // Request ID (0 for notifications)
    pub method: String,             // "worktree.create", "terminal.send", etc.
    pub payload: serde_json::Value, // Method-specific args
    pub timestamp: u64,             // Unix ms
    pub auth_token: Option<String>, // For remote/WebSocket
}
```

### Response
```rust
#[derive(Serialize, Deserialize)]
pub struct Response {
    pub id: u64,                    // Matches request ID
    pub result: Option<serde_json::Value>,
    pub error: Option<RpcError>,
}

#[derive(Serialize, Deserialize)]
pub struct RpcError {
    pub code: i32,                  // JSON-RPC error codes
    pub message: String,
    pub data: Option<serde_json::Value>,
}
```

## Method Naming Convention
- `namespace.action` (e.g., `worktree.create`, `terminal.read`, `agent.launch`)
- Namespaces: `worktree`, `terminal`, `agent`, `session`, `git`, `ssh`, `browser`, `plugin`, `bot`, `system`

## Authentication
- Local (Unix socket/named pipe): SO_PEERCRED / GetNamedPipeClientProcessId — trust local user
- WebSocket: Bearer token from `orca-runtime.json` (generated at daemon start)
- Remote: mTLS or SSH tunnel (future)

## Connection Lifecycle
1. Daemon starts → creates listeners (Unix socket, named pipe, WS)
2. Daemon writes `orca-runtime.json` with auth token + endpoints
3. CLI reads JSON → connects → authenticates
4. UI connects (in-process channel or IPC)
5. Heartbeat ping/pong every 30s
6. Graceful shutdown: drain requests, close listeners

## Concurrency Model
- Daemon: Single tokio runtime, multiple tasks
- Each connection: Dedicated task for read loop, shared write half
- Request handling: Spawn per-request task (bounded semaphore)
- Backpressure: TCP_NODELAY, socket buffers, application-level flow control

## RPC Definitions (Sample)

### Worktree
```rust
// worktree.create
{ "repo_path": "/path/to/repo", "branch": "feature-x", "base": "main" }
// → { "worktree_id": "wt-123", "path": "/path/to/repo-worktrees/feature-x" }

// worktree.list
{ "repo_path": "/path/to/repo" }
// → [ { "id", "path", "branch", "head_commit", "is_active" }, ... ]

// worktree.delete
{ "worktree_id": "wt-123", "force": false }
```

### Terminal
```rust
// terminal.create
{ "worktree_id": "wt-123", "cols": 120, "rows": 40, "shell": "auto" }
// → { "terminal_id": "term-456", "pty_fd": 12 }  // FD passed via SCM_RIGHTS

// terminal.send
{ "terminal_id": "term-456", "data": "ls\n" }

// terminal.read
{ "terminal_id": "term-456", "since_seq": 100 }
// → { "output": "...", "seq": 150 }

// terminal.resize
{ "terminal_id": "term-456", "cols": 150, "rows": 50 }
```

### Agent
```rust
// agent.launch
{ "worktree_id": "wt-123", "agent": "claude-code", "mode": "chat", "initial_prompt": "..." }
// → { "session_id": "sess-789", "terminal_id": "term-456" }

// agent.list
{}
// → [ { "id", "name", "version", "available", "config_path" }, ... ]
```

### Git
```rust
// git.diff
{ "worktree_id": "wt-123", "base": "HEAD~1" }
// → { "files": [ { "path", "status", "additions", "deletions", "patch" }, ... ] }

// git.commit
{ "worktree_id": "wt-123", "message": "feat: ...", "sign_off": true }

// git.push
{ "worktree_id": "wt-123", "remote": "origin", "force": false }
```

## In-Process Communication (UI ↔ Runtime)

Since GPUI is single-process, UI and runtime can share memory:
- Use `tokio::sync::mpsc` channels for async communication
- Runtime holds `Sender<RuntimeCommand>`, UI holds `Receiver<RuntimeEvent>`
- Avoids serialization overhead for high-frequency events (terminal output, agent status)

```rust
// Runtime → UI events (high frequency)
pub enum RuntimeEvent {
    TerminalOutput { terminal_id: TerminalId, data: Bytes, seq: u64 },
    AgentStatusChange { session_id: SessionId, status: AgentStatus },
    WorktreeChanged { worktree_id: WorktreeId, change: WorktreeChange },
    GitIndexUpdate { repo_path: PathBuf },
    // ...
}

// UI → Runtime commands
pub enum RuntimeCommand {
    CreateWorktree { ... },
    LaunchAgent { ... },
    SendTerminalInput { ... },
    // ...
}
```

## Mobile/Remote Relay

```
Mobile App ←WS→ Cloud Relay ←WS→ Desktop Daemon
```

- Cloud relay: Stateless WebSocket proxy with auth
- Desktop daemon: Registers with relay on startup
- Mobile: Connects to relay, authenticates, gets forwarded to desktop
- Push notifications: Firebase/APNs via relay

## Error Handling
- Transport errors → reconnect with exponential backoff
- RPC errors → return `RpcError` with code
- Timeouts: 30s default, configurable per-method
- Idempotency keys for mutating operations

## Testing Strategy
- Contract tests: Shared `orca-ipc` crate with method definitions
- Property tests: Round-trip serialization
- Integration tests: Spin up daemon, drive via CLI
- Chaos tests: Kill connections mid-request, verify recovery