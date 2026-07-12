//! Grid and cell types.

/// A single grid square.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Cell {
    /// A blocked/black square that takes no entry.
    Block,
    /// A fillable square.
    Fill(FillCell),
}

/// The state of a fillable square.
///
/// `solution` is what the puzzle says goes here (may be absent for puzzles
/// distributed without an answer key). `entry` is what the solver has typed
/// so far. Both are strings rather than `char` to allow rebus squares
/// (multiple characters in one cell), which both `.puz` and `.ipuz` support.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FillCell {
    pub solution: Option<String>,
    pub entry: Option<String>,
    /// Clue number displayed in this cell, if it starts an across/down word.
    pub number: Option<u32>,
    pub circled: bool,
    pub shaded: bool,
}

/// A rectangular crossword grid stored in row-major order.
#[derive(Debug, Clone)]
pub struct Grid {
    pub width: usize,
    pub height: usize,
    cells: Vec<Cell>,
}

impl Grid {
    /// Create a grid from cells in row-major order. Panics if the number of
    /// cells doesn't match `width * height`.
    pub fn new(width: usize, height: usize, cells: Vec<Cell>) -> Self {
        assert_eq!(
            cells.len(),
            width * height,
            "cell count {} does not match {width}x{height} grid",
            cells.len()
        );
        Self {
            width,
            height,
            cells,
        }
    }

    fn index(&self, row: usize, col: usize) -> usize {
        row * self.width + col
    }

    pub fn get(&self, row: usize, col: usize) -> Option<&Cell> {
        if row < self.height && col < self.width {
            Some(&self.cells[self.index(row, col)])
        } else {
            None
        }
    }

    pub fn get_mut(&mut self, row: usize, col: usize) -> Option<&mut Cell> {
        if row < self.height && col < self.width {
            let idx = self.index(row, col);
            Some(&mut self.cells[idx])
        } else {
            None
        }
    }

    pub fn cells(&self) -> &[Cell] {
        &self.cells
    }
}
