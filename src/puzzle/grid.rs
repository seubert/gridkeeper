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

    fn is_fillable(&self, row: usize, col: usize) -> bool {
        matches!(self.get(row, col), Some(Cell::Fill(_)))
    }

    /// Assigns clue numbers to cells using the standard crossword numbering
    /// rule (a fillable cell starts a number if it begins an across word
    /// and/or a down word — i.e. nothing fillable immediately to the
    /// left/above, and at least one more fillable cell to the right/below),
    /// and returns the numbered cells in reading order (top-to-bottom,
    /// left-to-right).
    ///
    /// Formats like `.puz` don't store clue numbers or cell-to-clue
    /// mappings directly; this reproduces them from the grid shape so the
    /// parser can zip the returned list 1:1 against the file's clue text
    /// list (across before down for a shared number, matching `.puz`
    /// convention). Formats that already embed numbering (e.g. `.ipuz`) may
    /// not need this.
    pub fn assign_numbers(&mut self) -> Vec<NumberedCell> {
        let (width, height) = (self.width, self.height);
        let mut numbered = Vec::new();
        let mut next_number = 1u32;

        for row in 0..height {
            for col in 0..width {
                if !self.is_fillable(row, col) {
                    continue;
                }

                let blocked_left = col == 0 || !self.is_fillable(row, col - 1);
                let starts_across = blocked_left && self.is_fillable(row, col + 1);

                let blocked_above = row == 0 || !self.is_fillable(row - 1, col);
                let starts_down = blocked_above && self.is_fillable(row + 1, col);

                if !starts_across && !starts_down {
                    continue;
                }

                if let Some(Cell::Fill(fill)) = self.get_mut(row, col) {
                    fill.number = Some(next_number);
                }
                numbered.push(NumberedCell {
                    row,
                    col,
                    number: next_number,
                    starts_across,
                    starts_down,
                });
                next_number += 1;
            }
        }

        numbered
    }
}

/// A cell that starts an across and/or down entry, as produced by
/// [`Grid::assign_numbers`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NumberedCell {
    pub row: usize,
    pub col: usize,
    pub number: u32,
    pub starts_across: bool,
    pub starts_down: bool,
}
