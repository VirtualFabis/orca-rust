//! Terminal buffer with scrollback

use std::sync::{Arc, Mutex};
use vte::Parser;
use vte::Perform;

/// Terminal buffer with scrollback support
pub struct TerminalBuffer {
    scrollback: Vec<Vec<Cell>>,
    cursor_row: usize,
    cursor_col: usize,
    max_scrollback: usize,
    parser: Parser,
    screen: Screen,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cell {
    pub char: char,
    pub fg: Color,
    pub bg: Color,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Default for Color {
    fn default() -> Self {
        Self { r: 255, g: 255, b: 255 }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Screen {
    pub rows: usize,
    pub cols: usize,
    pub cursor_row: usize,
    pub cursor_col: usize,
}

impl TerminalBuffer {
    pub fn new(max_scrollback: usize) -> Self {
        Self {
            scrollback: Vec::new(),
            cursor_row: 0,
            cursor_col: 0,
            max_scrollback,
            parser: Parser::new(),
            screen: Screen { rows: 24, cols: 80, cursor_row: 0, cursor_col: 0 },
        }
    }

    pub fn resize(&mut self, rows: u16, cols: u16) {
        self.screen.rows = rows as usize;
        self.screen.cols = cols as usize;
        // Resize scrollback buffer
        for line in &mut self.scrollback {
            line.resize(cols as usize, Cell::default());
        }
    }

    pub fn write(&mut self, data: &[u8]) {
        for &byte in data {
            self.parser.advance(&mut self.screen, byte);
        }
    }

    pub fn read_all(&self) -> Vec<u8> {
        // Convert screen to bytes
        let mut result = Vec::new();
        for row in 0..self.screen.rows {
            for col in 0..self.screen.cols {
                if let Some(cell) = self.get_cell(row, col) {
                    result.extend(cell.char.to_string().as_bytes());
                }
            }
            result.push(b'\n');
        }
        result
    }

    fn get_cell(&self, row: usize, col: usize) -> Option<Cell> {
        if row < self.scrollback.len() && col < self.scrollback[row].len() {
            Some(self.scrollback[row][col])
        } else {
            None
        }
    }
}

impl Perform for Screen {
    fn print(&mut self, c: char) {
        if self.cursor_col < self.cols {
            // Would write cell here
            self.cursor_col += 1;
        }
    }

    fn execute(&mut self, byte: u8) {
        match byte {
            b'\n' => {
                self.cursor_row += 1;
                self.cursor_col = 0;
            }
            b'\r' => {
                self.cursor_col = 0;
            }
            b'\t' => {
                self.cursor_col = (self.cursor_col + 8) & !7;
            }
            _ => {}
        }
    }

    fn csi_dispatch(&mut self, params: &vte::Params, intermediates: &[u8], ignore: bool, action: char) {
        match action {
            'H' | 'f' => { // Cursor position
                let row = params.get(0).unwrap_or(1) as usize;
                let col = params.get(1).unwrap_or(1) as usize;
                self.cursor_row = row.saturating_sub(1).min(self.rows.saturating_sub(1));
                self.cursor_col = col.saturating_sub(1).min(self.cols.saturating_sub(1));
            }
            'J' => { // Erase in display
                // Would clear screen
            }
            'K' => { // Erase in line
                // Would clear line
            }
            'm' => { // SGR
                // Would handle colors/styles
            }
            _ => {}
        }
    }

    fn esc_dispatch(&mut self, intermediates: &[u8], ignore: bool, byte: u8) {
        // Handle escape sequences
    }
}

impl Default for Cell {
    fn default() -> Self {
        Self {
            char: ' ',
            fg: Color::default(),
            bg: Color { r: 0, g: 0, b: 0 },
            bold: false,
            italic: false,
            underline: false,
        }
    }
}

/// PTY handle for reading/writing
pub struct PtyHandle {
    reader: Box<dyn tokio::io::AsyncRead + Send + Unpin>,
    writer: Box<dyn tokio::io::AsyncWrite + Send + Unpin>,
    pid: Option<u32>,
}

impl PtyHandle {
    pub fn new(
        reader: Box<dyn tokio::io::AsyncRead + Send + Unpin>,
        writer: Box<dyn tokio::io::AsyncWrite + Send + Unpin>,
        pid: Option<u32>,
    ) -> Self {
        Self { reader, writer, pid }
    }

    pub fn reader(&mut self) -> &mut dyn tokio::io::AsyncRead {
        &mut *self.reader
    }

    pub fn writer(&mut self) -> &mut dyn tokio::io::AsyncWrite {
        &mut *self.writer
    }

    pub fn pid(&self) -> Option<u32> {
        self.pid
    }

    pub async fn resize(&mut self, size: crate::TerminalSize) -> Result<()> {
        // Would resize PTY
        Ok(())
    }

    pub async fn kill(&mut self) -> Result<()> {
        if let Some(pid) = self.pid {
            #[cfg(unix)]
            {
                use nix::sys::signal::{kill, Signal};
                use nix::unistd::Pid;
                kill(Pid::from_raw(pid as i32), Signal::SIGTERM)?;
            }
            #[cfg(windows)]
            {
                // Windows process termination
            }
        }
        Ok(())
    }
}

impl From<orca_core::TerminalSize> for portable_pty::PtySize {
    fn from(size: orca_core::TerminalSize) -> Self {
        Self {
            rows: size.rows,
            cols: size.cols,
            pixel_width: 0,
            pixel_height: 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_buffer_creation() {
        let buffer = TerminalBuffer::new(1000);
        assert_eq!(buffer.max_scrollback, 1000);
    }
}