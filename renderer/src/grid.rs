//! Cell-based grid for terminal-native diffing

/// A single terminal cell
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Cell {
    pub glyph: char,
    pub fg: u8,     // ANSI color index (simplified)
    pub bg: u8,
    pub bold: bool,
    pub generation: u16,
}

impl Default for Cell {
    fn default() -> Self {
        Self { glyph: ' ', fg: 7, bg: 0, bold: false, generation: 0 }
    }
}

/// Double-buffered grid for dirty rect tracking
pub struct Grid {
    pub width: usize,
    pub height: usize,
    pub front: Vec<Cell>,
    pub back: Vec<Cell>,
    pub dirty: bool,
}

impl Grid {
    pub fn new(width: usize, height: usize) -> Self {
        let size = width * height;
        Self {
            width,
            height,
            front: vec![Cell::default(); size],
            back: vec![Cell::default(); size],
            dirty: true,
        }
    }

    /// Swap front/back buffers
    pub fn swap(&mut self) {
        std::mem::swap(&mut self.front, &mut self.back);
        self.dirty = false;
    }

    /// Write to back buffer
    pub fn set(&mut self, x: usize, y: usize, cell: Cell) {
        if x < self.width && y < self.height {
            self.back[y * self.width + x] = cell;
            self.dirty = true;
        }
    }
}
