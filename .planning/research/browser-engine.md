# Research: Embedded Browser Engine (WPE WebKit)

## Decision: WPE WebKit over Servo

**Servo** is not production-ready for embedding (as of 2026):
- No stable embedding API
- Incomplete web platform support
- No Windows support (Linux/macOS only)
- Used primarily as browser engine, not embeddable widget

**WPE WebKit** (Web Platform Embedder) is the WebKit port for embedded systems:
- Used in production: Sony PlayStation, Tesla, embedded devices, Qt WebEngine alternative
- Stable C API (`wpe-webkit.h`, `wpe-fdo.h`)
- Full web platform support (WebKitGTK/WebKitWPE share core)
- Hardware-accelerated compositing
- Multiple backends: Wayland, X11, DRM/KMS, Windows (via WebView2 shim), macOS (via WebKit C API)

## Integration Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                      GPUI Application                        │
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────┐  │
│  │  Terminal   │  │   Editor    │  │   Browser Pane      │  │
│  │  (GPUI)     │  │  (GPUI)     │  │  (WebKit Texture)   │  │
│  └─────────────┘  └─────────────┘  └─────────────────────┘  │
└─────────────────────────────────────────────────────────────┘
                              │
                    ┌─────────┴─────────┐
                    │  orca-browser     │
                    │  (Rust FFI layer) │
                    └─────────┬─────────┘
                              │
              ┌───────────────┼───────────────┐
              ▼               ▼               ▼
        ┌──────────┐  ┌────────────┐  ┌────────────┐
        │ Linux    │  │ Windows    │  │ macOS      │
        │ WPE      │  │ WebView2   │  │ WebKit     │
        │ WebKit   │  │ (Edge)     │  │ (Cocoa)    │
        └──────────┘  └────────────┘  └────────────┘
```

## Platform-Specific Backends

### Linux: WPE WebKit (Native)
- `wpe-webkit` + `wpe-backend-fdo` (Wayland/X11)
- Direct GPU buffer sharing via DMABUF/Wayland protocols
- Best performance, full control

### Windows: WebView2 (Microsoft Edge)
- `webview2` crate (Rust bindings to WebView2 SDK)
- Evergreen (auto-updating) or fixed version
- Hardware acceleration via D3D11
- Most compatible with web content

### macOS: WebKit (Cocoa WebView)
- `webkit2gtk` not available; use `WebKit` framework via `objc2`/`cocoa`
- Or use `wkwebview` crate (WKWebView bindings)
- Hardware acceleration via Metal

## FFI Layer Design (`orca-browser` crate)

```rust
// Core traits for platform abstraction
pub trait BrowserEngine: Send + Sync {
    fn new(config: BrowserConfig) -> Result<Self>;
    fn load_url(&mut self, url: &str) -> Result<()>;
    fn evaluate_js(&mut self, script: &str) -> Result<JsValue>;
    fn get_texture(&self) -> Option<GpuTexture>; // For GPUI compositing
    fn handle_input(&mut self, event: InputEvent) -> Result<()>;
    fn resize(&mut self, width: u32, height: u32) -> Result<()>;
}

// Platform implementations
#[cfg(target_os = "linux")]
mod wpe;
#[cfg(target_os = "windows")]
mod webview2;
#[cfg(target_os = "macos")]
mod webkit_cocoa;
```

## Design Mode Implementation

Original Orca "Design Mode" features:
1. Click element → copy HTML/CSS/selector
2. Cropped screenshot of element
3. Send to agent chat

Implementation approach:
- Inject content script via `evaluate_js` on page load
- Content script handles click, computes selector, captures element bounds
- Use `element.getBoundingClientRect()` + `html2canvas`-style capture
- Return structured data: `{ html, css, selector, screenshotBase64, bounds }`

## Browser Automation (CDP-like)

For agent-driven browser control:
- Implement CDP (Chrome DevTools Protocol) subset
- Or use WebDriver BiDi (emerging standard)
- Expose via `orca-browser` API to runtime

## Security Model

- Each browser pane = separate WebKit process (site isolation)
- Content scripts run in isolated world
- No direct filesystem access from content
- IPC to host for file operations (via `orca-runtime`)

## Dependencies

| Platform | System Deps | Rust Crates |
|----------|-------------|-------------|
| Linux | `libwebkit2gtk-4.1-dev`, `libwpe-webkit-1.0-dev`, `libwpe-backend-fdo-1.0-dev` | `wpe-webkit-sys`, `wpe-fdo-sys`, `gtk4-sys` |
| Windows | WebView2 Runtime (Evergreen) | `webview2`, `webview2-com`, `windows` |
| macOS | Xcode Command Line Tools | `webkit2gtk-sys` (if using GTK) or `objc2`, `cocoa`, `webkit` |

## Open Questions
- [ ] GPU texture sharing: DMABUF on Linux, D3D11 shared handle on Windows, IOSurface on macOS
- [ ] Input event coordinate translation (GPUI → WebKit)
- [ ] Process isolation vs. memory overhead (one WebKit process per pane?)
- [ ] Printing/PDF generation support
- [ ] Extension support (unlikely needed for Orca use case)