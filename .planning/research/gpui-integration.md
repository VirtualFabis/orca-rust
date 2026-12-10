# Research: GPUI Integration

## Overview
GPUI is the GPU-accelerated UI framework developed by Zed Industries for the Zed editor. It uses a retained-mode architecture with GPU rendering via wgpu.

## Key Characteristics
- **Language:** Pure Rust
- **Rendering:** wgpu (Vulkan/Metal/DX12/WebGPU)
- **Architecture:** Retained-mode with entity-component system
- **Async:** Built on tokio
- **Input:** Cross-platform via raw-window-handle/winit
- **Text Shaping:** cosy-text (HarfBuzz-based)
- **Accessibility:** Platform-native (UIA/AT-SPI/AccessibilityKit)

## Integration Challenges for Orca

### 1. Terminal Emulation
- No built-in terminal widget — need to build or port xterm.js equivalent
- Options:
  - Port `xterm-rs` / `alacritty-terminal` to GPUI
  - Build GPU-accelerated terminal from scratch (like Zed's terminal)
  - Embed `vte` parser + custom GPU renderer

### 2. Code Editor
- Zed's editor is GPUI-based but not extracted as a library
- Options:
  - Build Monaco-like editor in GPUI (huge effort)
  - Embed `lapce`/`xi-editor` core with GPUI frontend
  - Use `gpui-component` ecosystem (early stage)

### 3. Embedded Browser (wry)
- Use `wry` crate (Tauri's webview library) for native webviews
- Windows: WebView2 (Edge), macOS: WKWebView, Linux: WebKitGTK
- Embed as native child window/view (HWND on Windows, NSView on macOS, GtkWidget on Linux) inside GPUI window
- GPUI manages window layout; wry webview positioned as child when browser pane active
- Input forwarding handled by OS (webview is native control)
- No GPU texture compositing needed — native rendering

### 4. Plugin System
- GPUI apps are single-process — plugins need isolation
- Options:
  - WASM plugins (wasmtime) with GPUI host API
  - Separate processes with IPC (like Electron)
  - Dynamic loading (.so/.dll) with capability-based security

### 5. Multi-Window Support
- GPUI supports multiple windows via `App::new_window()`
- Each window has own `WindowContext`
- Need to manage window state, focus, splits across windows

## GPUI Crate Status (2026)
- `gpui` — core framework (published by Zed team)
- `gpui-component` — community components (early)
- `cosy-text` — text shaping
- `wgpu` — GPU abstraction

## Migration Path from Electron
| Electron Concept | GPUI Equivalent |
|------------------|-----------------|
| BrowserWindow | `Window` + `WindowContext` |
| IPC (main↔renderer) | In-process (single binary) or custom IPC |
| webContents | Custom GPUI elements |
| preload script | N/A (no sandbox boundary) |
| contextBridge | N/A |
| Node.js APIs | Rust stdlib + crates |

## Recommendation
1. Start with `orca-ui` crate as GPUI application
2. Build terminal widget using `vte` + custom GPU renderer (reference: Zed terminal, Alacritty)
3. For editor: evaluate `lapce` core extraction or build minimal editor first
4. For browser: create `orca-browser` crate with `wry`, embed native child window in GPUI
5. For plugins: design WASM-based plugin system from start (wasmtime + wit)

## Open Questions
- [ ] GPUI stability/compatibility policy (pre-1.0)
- [ ] Text input complexity (IME, dead keys, compose)
- [ ] Accessibility tree completeness
- [ ] Performance with many terminal panes + browser + editor
- [ ] Hot-reload during development