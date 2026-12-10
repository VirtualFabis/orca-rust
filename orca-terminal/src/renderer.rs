//! GPU terminal renderer (placeholder for GPUI integration)

use orca_core::Result;
use crate::buffer::{TerminalBuffer, Cell, Color};

/// GPU renderer for terminal (will integrate with GPUI)
pub struct GpuRenderer {
    // GPUI renderer would go here
}

impl GpuRenderer {
    pub fn new() -> Result<Self> {
        Ok(Self {})
    }

    pub fn render(&mut self, buffer: &TerminalBuffer) -> Result<()> {
        // Would render to GPU texture
        Ok(())
    }

    pub fn resize(&mut self, width: u32, height: u32) -> Result<()> {
        Ok(())
    }
}

impl Default for GpuRenderer {
    fn default() -> Self {
        Self::new().unwrap()
    }
}

/// Software renderer fallback
pub struct SoftwareRenderer {
    width: u32,
    height: u32,
}

impl SoftwareRenderer {
    pub fn new(width: u32, height: u32) -> Self {
        Self { width, height }
    }

    pub fn render(&mut self, buffer: &TerminalBuffer) -> Result<Vec<u8>> {
        // Render to CPU buffer
        let mut pixels = vec![0u8; (self.width * self.height * 4) as usize];
        
        // Simple cell rendering
        for row in 0..buffer.screen.rows.min(self.height as usize) {
            for col in 0..buffer.screen.cols.min(self.width as usize) {
                if let Some(cell) = buffer.get_cell(row, col) {
                    let idx = ((row * self.width as usize + col) * 4) as usize;
                    pixels[idx] = cell.fg.r;
                    pixels[idx + 1] = cell.fg.g;
                    pixels[idx + 2] = cell.fg.b;
                    pixels[idx + 3] = 255;
                }
            }
        }
        
        Ok(pixels)
    }
}

impl Default for SoftwareRenderer {
    fn default() -> Self {
        Self::new(800, 600)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_renderer_creation() {
        let renderer = SoftwareRenderer::new(800, 600);
        assert_eq!(renderer.width, 800);
        assert_eq!(renderer.height, 600);
    }
}