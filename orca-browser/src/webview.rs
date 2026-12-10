//! Browser webview wrapper

use orca_core::{Result, TerminalId};
use wry::WebView;

/// Browser webview
pub struct BrowserWebview {
    webview: Option<WebView>,
}

impl BrowserWebview {
    pub fn new() -> Result<Self> {
        // TODO: Initialize wry webview
        Ok(Self { webview: None })
    }

    pub fn navigate(&self, url: &str) -> Result<()> {
        // TODO: Implement navigation
        Ok(())
    }

    pub fn evaluate(&self, js: &str) -> Result<String> {
        // TODO: Implement JS evaluation
        Ok(String::new())
    }
}

impl Default for BrowserWebview {
    fn default() -> Self {
        Self::new().unwrap()
    }
}