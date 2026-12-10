//! Terminal buffer

use orca_core::TerminalSize;
use std::collections::VecDeque;

/// Terminal buffer with scrollback
pub struct TerminalBuffer {
    grid: Vec<Vec<Cell>>,
    scrollback: VecDeque<Vec<Cell>>,
    cursor_row: usize,
    cursor_col: usize,
    max_scrollback: usize,
    size: TerminalSize,
}

/// Terminal cell
#[derive(Debug, Clone, Default)]
pub struct Cell {
    pub char: char,
    pub fg: Option<u32>,
    pub bg: Option<u32>,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
}

impl TerminalBuffer {
    pub fn new(size: TerminalSize, max_scrollback: usize) -> Self {
        let grid = vec![vec![Cell::default(); size.cols as usize]; size.rows as usize];
        Self {
            grid,
            scrollback: VecDeque::with_capacity(max_scrollback),
            cursor_row: 0,
            cursor_col: 0,
            max_scrollback,
            size,
        }
    }

    pub fn resize(&mut self, size: TerminalSize) {
        // TODO: Implement resize
        self.size = size;
    }

    pub fn write(&mut self, data: &[u8]) {
        // TODO: Implement VT parsing and buffer writing
    }

    pub fn get_line(&self, row: usize) -> Option<&Vec<Cell>> {
        self.grid.get(row)
    }
}