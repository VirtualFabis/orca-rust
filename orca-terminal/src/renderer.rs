//! Terminal GPU renderer

use crate::buffer::TerminalBuffer;
use orca_core::TerminalSize;

/// Terminal GPU renderer for GPUI
pub struct TerminalRenderer {
    // TODO: Add GPU resources (glyph atlas, textures, etc.)
}

impl TerminalRenderer {
    pub fn new() -> Self {
        Self {}
    }

    pub fn render(&mut self, buffer: &TerminalBuffer, size: TerminalSize) {
        // TODO: Implement GPU rendering
    }

    pub fn resize(&mut self, size: TerminalSize) {
        // TODO: Handle resize
    }
}

impl Default for TerminalRenderer {
    fn default() -> Self {
        Self::new()
    }
}