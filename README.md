# Orca Rust

A from-scratch Rust rewrite of [stablyai/orca](https://github.com/stablyai/orca),
an Agent Development Environment for running AI coding agents in isolated Git
worktrees.

> **Project status:** Pre-development. Orca Rust is currently in Phase 0
> (Foundation); the Rust workspace and application binaries have not been
> implemented yet.

## Vision

Orca Rust aims to provide a native, cross-platform desktop IDE for coordinating
multiple AI coding agents alongside terminals, editors, diffs, and an embedded
browser.

Planned capabilities include:

- Parallel agent worktrees for Claude Code, Codex, Gemini, Cursor, and custom agents
- GPUI-based split panes, tabs, command palette, and quick open
- GPU-accelerated terminal emulation and persistent scrollback
- Tree-sitter editing and Language Server Protocol support
- Unified diff review with inline comments sent back to agents
- Embedded browser automation and Design Mode
- SSH, WSL, and cloud worktree execution
- A scripting-friendly `orca` CLI and headless daemon mode
- Mobile pairing, bots, plugins, and cloud relay support

Full feature requirements are tracked in
[`.planning/REQUIREMENTS.md`](.planning/REQUIREMENTS.md).

## Architecture

The planned application separates a GPUI frontend from a runtime daemon.

```text
orca-ui  <--- IPC (Unix socket, named pipe, or WebSocket) --->  orca-runtime
                                                                  |
                                  +-------------------------------+---------------+
                                  |                               |               |
                               agents                           terminals           Git
                            (Claude, Codex)                    (portable-pty)      (gix)
```

| Area | Planned technology |
|---|---|
| Desktop UI | [GPUI](https://github.com/zed-industries/zed/tree/main/gpui) |
| Async runtime | Tokio |
| Terminal backend | portable-pty |
| Browser | wry with WebView2, WKWebView, or WebKitGTK |
| Git | gix |
| SSH | russh |
| Persistence | SQLite with sqlx |
| IPC/RPC | Tokio channels, serde, Unix sockets/named pipes/WebSockets |

The intended workspace includes dedicated crates for core types, runtime,
IPC, Git, SSH, terminals, browser, CLI, GPUI, plugins, bots, cloud, mobile,
and integration tests.

Architecture and implementation decisions are maintained in
[`.planning/PROJECT.md`](.planning/PROJECT.md) and
[`.planning/STATE.md`](.planning/STATE.md).

## Development Status

The repository is in **Phase 0: Foundation**. The implementation roadmap covers:

| Phase | Area |
|---|---|
| 0 | Cargo workspace, core types, CI, and developer setup |
| 1 | Runtime daemon, IPC, worktrees, Git, SSH, and persistence |
| 2 | PTY management and GPU terminal rendering |
| 3 | Agent orchestration and chat |
| 4 | GPUI application shell and workspace UI |
| 5+ | Editor and diff review, browser, remote execution, CLI, review, mobile, bots, plugins, and release hardening |

See [`.planning/ROADMAP.md`](.planning/ROADMAP.md) for the full phase plan and
current architecture questions.

## Building

The Rust workspace and build instructions are not available until Phase 0 is
implemented. The target environment is:

- Rust 1.82 or newer
- Windows 11, macOS 13+, or Linux
- Vulkan 1.2+, Metal, or DirectX 12 for the GPU-accelerated UI

## Contributing

Contributions should follow the architecture decisions and requirements in
`.planning/`. Phase 0 will introduce the workspace structure, contributor
guidelines, formatting configuration, and continuous-integration checks.

## License

License details have not been added yet.

## Related Projects

- [Original Orca](https://github.com/stablyai/orca)
