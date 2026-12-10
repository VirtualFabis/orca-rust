# Research: Plugin System Architecture

## Requirements (from Original Orca)
- Themes, editors, languages, panels
- Community plugin registry
- Installation validation, sandboxing
- Hot reload during development
- Plugin API for: UI contributions, commands, event hooks, terminal/editor/browser integration

## Design: WASM-Based Plugin System

### Why WASM?
- **Sandboxing:** Memory-safe, capability-based security (no direct syscalls)
- **Portability:** Same `.wasm` runs on Windows/macOS/Linux
- **Language Agnostic:** Plugins in Rust, TypeScript, Go, etc.
- **Hot Reload:** Swap modules without restarting host
- **Performance:** Near-native speed with wasmtime

### Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                        Host (orca-ui / orca-runtime)             │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────────────┐  │
│  │ Plugin       │  │ Capability   │  │ Host API (WIT)       │  │
│  │ Registry     │  │ Manager      │  │  - ui::*             │  │
│  └──────────────┘  └──────────────┘  │  - terminal::*       │  │
│         │                │           │  - editor::*         │  │
│         ▼                ▼           │  - git::*            │  │
│  ┌──────────────────────────────┐   │  - browser::*        │  │
│  │ wasmtime Runtime             │   │  - workspace::*      │  │
│  │  ┌────────────────────────┐  │   │  - agent::*          │  │
│  │  │ Plugin Instance (WASM) │  │   └──────────────────────┘  │
│  │  │  - Linear memory       │  │                              │
│  │  │  - Imported functions  │  │                              │
│  │  │  - Exported functions  │  │                              │
│  │  └────────────────────────┘  │                              │
│  └──────────────────────────────┘                              │
└─────────────────────────────────────────────────────────────────┘
```

### Plugin Manifest (`plugin.toml`)
```toml
[plugin]
name = "my-theme"
version = "1.0.0"
description = "Custom theme"
author = "user"
license = "MIT"
repository = "https://github.com/user/my-theme"

[capabilities]
# Fine-grained permissions
ui = true                    # Can contribute UI components
terminal_read = false        # Can read terminal output
terminal_write = false       # Can send terminal input
git_read = true              # Can read git status
git_write = false            # Can modify git state
browser_automation = false   # Can drive browser
agent_spawn = false          # Can launch agents
network = false              # Can make network requests
fs_read = ["workspace/**"]   # File system access (glob patterns)
fs_write = []

[contributions]
themes = ["themes/my-theme.json"]
commands = [
  { id = "my-theme.toggle", title = "Toggle Theme", category = "View" }
]
panels = [
  { id = "my-panel", title = "My Panel", component = "MyPanel" }
]
languages = [
  { id = "my-lang", extensions = [".mylang"], configuration = "languages/my-lang.json" }
]
keybindings = [
  { command = "my-theme.toggle", key = "ctrl+shift+t", when = "editorFocus" }
]
```

### Host API (WIT - WebAssembly Interface Types)

```wit
package orca:host@1.0.0;

interface ui {
    register-theme: func(theme: Theme) -> result<(), Error>
    register-panel: func(panel: PanelDef) -> result<PanelId, Error>
    register-command: func(cmd: CommandDef) -> result<CommandId, Error>
    show-notification: func(notification: Notification) -> result<(), Error>
}

interface terminal {
    create: func(config: TerminalConfig) -> result<TerminalId, Error>
    write: func(id: TerminalId, data: list<u8>) -> result<(), Error>
    resize: func(id: TerminalId, cols: u32, rows: u32) -> result<(), Error>
    on-output: func(id: TerminalId, callback: func(data: list<u8>)) -> result<(), Error>
}

interface workspace {
    get-worktrees: func() -> result<list<Worktree>, Error>
    get-active-worktree: func() -> result<Option<Worktree>, Error>
    open-worktree: func(path: string) -> result<Worktree, Error>
    create-worktree: func(repo: string, branch: string) -> result<Worktree, Error>
}

interface git {
    diff: func(worktree: WorktreeId, base: string) -> result<Diff, Error>
    status: func(worktree: WorktreeId) -> result<Status, Error>
    commit: func(worktree: WorktreeId, message: string) -> result<Commit, Error>
}

interface agent {
    launch: func(config: AgentLaunchConfig) -> result<SessionId, Error>
    send-message: func(session: SessionId, message: string) -> result<(), Error>
    on-status-change: func(session: SessionId, callback: func(status: AgentStatus)) -> result<(), Error>
}
```

### Capability-Based Security
- Each plugin declares required capabilities in manifest
- Host grants capabilities at install time (user consent)
- Runtime enforcement: wasmtime `ResourceLimiter` + host function checks
- Network: Only allowed if `network = true` + explicit allowlist
- FS: Scoped to declared patterns, resolved relative to workspace

### Plugin Lifecycle
1. **Discovery:** Scan `~/.orca/plugins/`, registry index
2. **Install:** Download `.wasm` + manifest → verify signature → store
3. **Load:** Instantiate wasmtime module → link host imports → call `init()`
4. **Activate:** Call `activate()` → plugin registers contributions
5. **Runtime:** Host calls plugin exports on events
6. **Deactivate:** Call `deactivate()` → cleanup
7. **Unload:** Drop instance → free memory

### Development Experience
- `orca plugin dev` — watch mode, hot reload on `.wasm` change
- `orca plugin new` — scaffold with `cargo generate` template
- TypeScript SDK: `npm create @orca/plugin` → compiles to WASM via `wasm-pack`
- Rust SDK: `cargo new --lib` + `crate-type = ["cdylib"]`

### Distribution
- Registry: GitHub-based (like cargo) or custom index
- Publishing: `orca plugin publish` → signs with developer key
- Verification: Host verifies signature + manifest hash on install
- Updates: Semver, automatic update check

### Migration from Electron Plugins
| Electron Plugin API | Orca WASM Equivalent |
|---------------------|----------------------|
| `vscode.window.registerTreeDataProvider` | `host::ui::register-panel` |
| `vscode.commands.registerCommand` | `host::ui::register-command` |
| `vscode.workspace.onDidChangeTextDocument` | `host::workspace::on-change` |
| `vscode.extensions.getExtension` | Not needed (WASM imports) |
| `require('vscode')` | `use orca_host::*` (Rust) / `import * as orca from '@orca/host'` (TS) |

## Open Questions
- [ ] wasmtime component model vs. core WASM (component model better for interfaces)
- [ ] Plugin-to-plugin communication (via host message bus?)
- [ ] Native plugins (for performance-critical: terminal, editor) — allow `.so`/`.dll` with stricter review?
- [ ] UI framework integration: GPUI components from WASM (need `gpui` in host, plugin returns element tree)
- [ ] State persistence for plugins (host-managed key-value store)