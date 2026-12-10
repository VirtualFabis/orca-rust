# Research: Embedded Browser Engine (wry)

## Decision: wry over WPE WebKit / Servo

**wry** is the Tauri team's library for embedding native webviews:
- **Windows:** WebView2 (Microsoft Edge, Evergreen)
- **macOS:** WKWebView (WebKit, Cocoa)
- **Linux:** WebKitGTK (GTK4)

**Advantages over WPE WebKit FFI:**
- Mature, production-tested (used by Tauri v1/v2, 100k+ apps)
- No manual FFI — safe Rust API
- Handles platform differences automatically
- Evergreen WebView2 on Windows (auto-updates, no bundling)
- Active maintenance by Tauri team
- Supports custom protocols, IPC, devtools, printing

**Why not Servo?**
- Not production-ready for embedding
- No stable embedding API
- Incomplete web platform support
- No Windows support

## Integration Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                      GPUI Application                            │
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────────┐  │
│  │  Terminal   │  │   Editor    │  │   Browser Pane          │  │
│  │  (GPUI)     │  │  (GPUI)     │  │  ┌───────────────────┐  │  │
│  └─────────────┘  └─────────────┘  │  │ wry WebView       │  │  │
│                                    │  │ (Native Child)    │  │  │
│  ┌─────────────────────────────┐   │  │ HWND / NSView /   │  │  │
│  │  orca-browser (wry wrapper) │   │  │ GtkWidget         │  │  │
│  │  - WebView lifecycle        │   │  └───────────────────┘  │  │
│  │  - GPUI embedding           │   └─────────────────────────┘  │
│  │  - Message channel (JS↔Rust)│                                  │
│  └─────────────────────────────┘                                  │
└─────────────────────────────────────────────────────────────────┘
```

## wry API Overview

```rust
use wry::{
    application::{
        event_loop::EventLoop,
        window::{Window, WindowBuilder},
    },
    webview::{WebView, WebViewBuilder},
};

// Create webview as child of existing window
let webview = WebViewBuilder::new()
    .with_url("https://example.com")
    .with_parent(&window)  // Critical: embed in GPUI window
    .with_ipc_handler(|_window, request| {
        // Handle messages from JS: window.ipc.postMessage(...)
    })
    .build()?;

// Control webview
webview.eval("document.title")?;
webview.print_to_pdf(PrintOptions::default())?;
webview.open_devtools();
```

## GPUI Embedding Strategy

### Challenge
GPUI creates its own window (via `raw-window-handle`/`winit`). We need to embed a native webview as a **child** of that window.

### Platform-Specific Child Window Handling

| Platform | GPUI Window Handle | WebView Child Type | Embedding Approach |
|----------|-------------------|-------------------|-------------------|
| **Windows** | `HWND` (via `RawWindowHandle::Win32`) | `HWND` (WebView2) | `SetParent(hwnd_webview, hwnd_gpui)` + `SetWindowPos` for positioning |
| **macOS** | `NSView*` (via `RawWindowHandle::AppKit`) | `WKWebView` (NSView subclass) | `addSubview:` + Auto Layout constraints |
| **Linux** | `GtkWidget*` (via `RawWindowHandle::Gtk`) | `WebKitWebView` (GtkWidget) | `gtk_container_add` + `gtk_widget_show_all` |

### Implementation in `orca-browser`

```rust
pub struct BrowserPane {
    webview: WebView,
    window_handle: RawWindowHandle,  // GPUI window handle
    bounds: Rect,                    // Current pane bounds in GPUI coords
}

impl BrowserPane {
    pub fn new(gpui_window: &gpui::Window, url: &str) -> Result<Self> {
        // Get raw window handle from GPUI
        let raw_handle = gpui_window.raw_window_handle();
        
        // Build webview with parent
        let webview = WebViewBuilder::new()
            .with_url(url)
            .with_parent(raw_handle)  // wry 0.58+ supports this
            .with_ipc_handler(Self::handle_ipc)
            .build()?;
        
        Ok(Self { webview, window_handle: raw_handle, bounds: Rect::default() })
    }
    
    pub fn set_bounds(&mut self, bounds: Rect) {
        self.bounds = bounds;
        // Platform-specific: resize/reposition child window
        self.webview.set_bounds(bounds.into());
    }
    
    pub fn navigate(&mut self, url: &str) -> Result<()> {
        self.webview.eval(&format!("window.location.href = '{}'", url))
    }
    
    fn handle_ipc(_window: &Window, request: String) {
        // Parse request from JS: { type: "designModeClick", selector: "...", html: "...", css: "..." }
    }
}
```

### GPUI Integration

```rust
// In GPUI component
struct BrowserPanel {
    browser: Option<BrowserPane>,
    url: String,
}

impl Render for BrowserPanel {
    fn render(&mut self, cx: &mut ViewContext<Self>) -> impl IntoElement {
        div()
            .id("browser-panel")
            .relative()
            .size_full()
            .on_mount(|view, cx| {
                // Get GPUI window handle
                let window = cx.window().clone();
                // Spawn async to create webview (needs event loop access)
                cx.spawn(async move |this, cx| {
                    let browser = BrowserPane::new(&window, &this.url).await?;
                    this.update(cx, |this, cx| {
                        this.browser = Some(browser);
                        cx.notify();
                    }).ok();
                }).detach();
            })
            .on_resize(|bounds, view, cx| {
                if let Some(browser) = &mut view.browser {
                    browser.set_bounds(bounds);
                }
            })
    }
}
```

## Design Mode Implementation

Original Orca "Design Mode" features:
1. Click element → copy HTML/CSS/selector
2. Cropped screenshot of element
3. Send to agent chat

### Implementation via wry

```rust
// Inject content script on page load
webview.eval(r#"
    document.addEventListener('click', (e) => {
        if (window.__orcaDesignMode) {
            e.preventDefault();
            e.stopPropagation();
            
            const el = e.target;
            const rect = el.getBoundingClientRect();
            const html = el.outerHTML;
            const css = getComputedStyle(el).cssText;
            const selector = generateSelector(el); // custom function
            
            // Screenshot via canvas
            html2canvas(el).then(canvas => {
                const screenshot = canvas.toDataURL('image/png');
                window.ipc.postMessage(JSON.stringify({
                    type: 'designModeResult',
                    html, css, selector, screenshot,
                    bounds: { x: rect.x, y: rect.y, width: rect.width, height: rect.height }
                }));
            });
        }
    }, true);
"#)?;

// Toggle design mode
webview.eval("window.__orcaDesignMode = true")?;
webview.eval("window.__orcaDesignMode = false")?;
```

## Browser Automation (CDP-like)

wry doesn't expose CDP directly, but we can implement a message channel:

```rust
// Rust → JS commands
webview.eval(r#"
    window.__orcaAutomation = {
        navigate: (url) => window.location.href = url,
        click: (selector) => document.querySelector(selector)?.click(),
        fill: (selector, value) => {
            const el = document.querySelector(selector);
            if (el) { el.value = value; el.dispatchEvent(new Event('input')); }
        },
        evaluate: (script) => eval(script),
        screenshot: () => html2canvas(document.body).then(c => c.toDataURL()),
        waitFor: (selector, timeout) => new Promise((resolve, reject) => {
            const el = document.querySelector(selector);
            if (el) return resolve(el);
            const observer = new MutationObserver(() => {
                if (document.querySelector(selector)) {
                    observer.disconnect();
                    resolve(document.querySelector(selector));
                }
            });
            observer.observe(document.body, { childList: true, subtree: true });
            setTimeout(() => { observer.disconnect(); reject('timeout'); }, timeout);
        })
    };
"#)?;

// Usage
webview.eval("window.__orcaAutomation.navigate('https://github.com')")?;
let result = webview.eval("window.__orcaAutomation.screenshot()")?;
```

## Rich Previews

- **PDF:** `webview.print_to_pdf()` or load PDF.js in webview
- **Markdown:** Render via marked.js in webview
- **Mermaid:** Render via mermaid.js in webview
- **Images:** Direct `<img>` in webview

## Dependencies

| Platform | System Deps | Rust Crates |
|----------|-------------|-------------|
| Windows | WebView2 Runtime (Evergreen, pre-installed on Win 10/11) | `wry`, `webview2` (transitive) |
| macOS | Xcode Command Line Tools (WebKit framework) | `wry` |
| Linux | `libwebkit2gtk-4.1-dev`, `gtk4` | `wry`, `gtk4` (transitive) |

## Security Model

- Each browser pane = separate `WebView` instance
- Custom protocol (`orca://`) for local resources
- IPC handler validates all messages from JS
- No direct filesystem access from content
- DevTools only in debug builds

## Open Questions

- [ ] GPUI window handle access: does GPUI expose `raw_window_handle()` publicly?
- [ ] Child window clipping: GPUI clips to pane bounds; webview must respect this
- [ ] Multi-window: each GPUI window needs its own webview children
- [ ] Hot reload: destroying/recreating webview on pane switch vs. show/hide
- [ ] Memory: WebView2 processes can be heavy; consider shared process mode
- [ ] Input focus: GPUI ↔ webview focus management (Tab key, IME)