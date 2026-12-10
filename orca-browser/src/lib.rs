//! # orca-browser
//!
//! Embedded browser using wry for orca-rust

pub mod webview;
pub mod automation;

pub use webview::BrowserWebview;
pub use automation::BrowserAutomation;