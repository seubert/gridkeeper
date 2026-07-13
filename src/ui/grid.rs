//! The crossword grid widget.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::widgets::Widget;

use crate::puzzle::{Cell, Grid};

/// Content size of each cell (excluding the 1-character grid lines drawn
/// around it): one line for the clue number (if any), plus room for the
/// current letter. These bounds keep cells legible on tiny terminals while
/// letting them grow to fill large ones, rather than staying pinned to one
/// fixed size regardless of available space.
const MIN_CELL_WIDTH: u16 = 3;
const MIN_CELL_HEIGHT: u16 = 2;
const MAX_CELL_WIDTH: u16 = 7;
const MAX_CELL_HEIGHT: u16 = 5;

/// Light single-line box-drawing characters used for the grid lines.
mod box_chars {
    pub const CORNER_TL: &str = "\u{250c}"; // ┌
    pub const CORNER_TR: &str = "\u{2510}"; // ┐
    pub const CORNER_BL: &str = "\u{2514}"; // └
    pub const CORNER_BR: &str = "\u{2518}"; // ┘
    pub const TEE_TOP: &str = "\u{252c}"; // ┬ (down + left + right)
    pub const TEE_BOTTOM: &str = "\u{2534}"; // ┴ (up + left + right)
    pub const TEE_LEFT: &str = "\u{251c}"; // ├ (up + down + right)
    pub const TEE_RIGHT: &str = "\u{2524}"; // ┤ (up + down + left)
    pub const CROSS: &str = "\u{253c}"; // ┼ (all four)
    pub const HORIZONTAL: &str = "\u{2500}"; // ─
    pub const VERTICAL: &str = "\u{2502}"; // │
}

/// The cell size (and resulting total grid size, including its own border
/// and interior grid lines) chosen by [`GridView::fit`] for a given amount
/// of available space.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GridFit {
    pub cell_width: u16,
    pub cell_height: u16,
    pub total_width: u16,
    pub total_height: u16,
}

/// Renders a [`Grid`] as a bordered table: a 1-character-wide/tall grid
/// line (with correctly-chosen box-drawing corner/tee/cross characters)
/// around and between every cell, so adjacent cells are visually distinct
/// instead of just floating content with nothing between them. Block
/// squares are drawn as a solid filled rectangle inside their cell's grid
/// lines (the lines themselves are always drawn uniformly, including
/// around/between block squares, so the grid's structure stays visible
/// everywhere).
pub struct GridView<'a> {
    pub grid: &'a Grid,
    /// Show the puzzle's solution letters rather than the solver's typed
    /// entries. Defaults to `true` at the call site for now, since there's
    /// no fill-in editing yet and this is the only way to visually confirm
    /// a puzzle parsed correctly; flip the default once solving input
    /// lands.
    pub show_solution: bool,
    pub fit: GridFit,
}

impl GridView<'_> {
    /// Choose the largest cell size (within sensible min/max bounds) that
    /// makes the whole grid \u2014 including its own border and interior grid
    /// lines \u2014 fit inside `available`, so a big terminal actually gets a
    /// big grid instead of a fixed tiny one. Returns `None` if the grid
    /// doesn't fit even at the minimum legible cell size.
    pub fn fit(grid: &Grid, available: (u16, u16)) -> Option<GridFit> {
        let (avail_w, avail_h) = available;
        if grid.width == 0 || grid.height == 0 {
            return None;
        }

        // total = cols * (cell + 1) + 1  (one line per cell, plus the
        // final closing line) => cell = (avail - 1) / cols - 1.
        let cell_width = (avail_w.saturating_sub(1) / grid.width as u16)
            .saturating_sub(1)
            .min(MAX_CELL_WIDTH);
        let cell_height = (avail_h.saturating_sub(1) / grid.height as u16)
            .saturating_sub(1)
            .min(MAX_CELL_HEIGHT);
        if cell_width < MIN_CELL_WIDTH || cell_height < MIN_CELL_HEIGHT {
            return None;
        }

        Some(GridFit {
            cell_width,
            cell_height,
            total_width: grid.width as u16 * (cell_width + 1) + 1,
            total_height: grid.height as u16 * (cell_height + 1) + 1,
        })
    }

    /// The total size the grid would need (lines included) at the smallest
    /// legible cell size. Useful for sizing/messaging when
    /// [`GridView::fit`] returns `None`.
    pub fn minimum_footprint(grid: &Grid) -> (u16, u16) {
        (
            grid.width as u16 * (MIN_CELL_WIDTH + 1) + 1,
            grid.height as u16 * (MIN_CELL_HEIGHT + 1) + 1,
        )
    }
}

impl Widget for GridView<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        if area.width < self.fit.total_width || area.height < self.fit.total_height {
            "(terminal too small to display this grid)".render(area, buf);
            return;
        }

        let pitch_x = self.fit.cell_width + 1;
        let pitch_y = self.fit.cell_height + 1;
        draw_grid_lines(
            self.grid.width,
            self.grid.height,
            pitch_x,
            pitch_y,
            (area.x, area.y),
            buf,
        );

        for row in 0..self.grid.height {
            for col in 0..self.grid.width {
                if let Some(cell) = self.grid.get(row, col) {
                    let x = area.x + 1 + col as u16 * pitch_x;
                    let y = area.y + 1 + row as u16 * pitch_y;
                    render_cell(cell, x, y, self.fit, buf, self.show_solution);
                }
            }
        }
    }
}

/// Draws the full grid of lines: `cols+1` vertical lines and `rows+1`
/// horizontal lines, with the correct box-drawing character at every
/// intersection (corners at the four outer corners, tees along the outer
/// edges, crosses in the interior).
fn draw_grid_lines(
    cols: usize,
    rows: usize,
    pitch_x: u16,
    pitch_y: u16,
    origin: (u16, u16),
    buf: &mut Buffer,
) {
    let style = Style::new().fg(Color::DarkGray);
    let (ox, oy) = origin;

    // Horizontal segments, one row of them per grid line (including the
    // top and bottom outer edges).
    for j in 0..=rows {
        let y = oy + j as u16 * pitch_y;
        for i in 0..cols {
            let seg_start = ox + i as u16 * pitch_x + 1;
            for dx in 0..(pitch_x - 1) {
                if let Some(c) = buf.cell_mut((seg_start + dx, y)) {
                    c.set_symbol(box_chars::HORIZONTAL).set_style(style);
                }
            }
        }
    }

    // Vertical segments, one column of them per grid line.
    for i in 0..=cols {
        let x = ox + i as u16 * pitch_x;
        for j in 0..rows {
            let seg_start = oy + j as u16 * pitch_y + 1;
            for dy in 0..(pitch_y - 1) {
                if let Some(c) = buf.cell_mut((x, seg_start + dy)) {
                    c.set_symbol(box_chars::VERTICAL).set_style(style);
                }
            }
        }
    }

    // Intersections (corners/tees/crosses), including the four grid
    // corners and every edge/interior junction.
    for j in 0..=rows {
        for i in 0..=cols {
            let x = ox + i as u16 * pitch_x;
            let y = oy + j as u16 * pitch_y;
            if let Some(c) = buf.cell_mut((x, y)) {
                c.set_symbol(intersection_glyph(i, j, cols, rows))
                    .set_style(style);
            }
        }
    }
}

/// The correct box-drawing character for the grid-line intersection at
/// column `i` (0..=cols) and row `j` (0..=rows), based on which of the four
/// cardinal directions have a line segment leaving that point.
fn intersection_glyph(i: usize, j: usize, cols: usize, rows: usize) -> &'static str {
    let up = j > 0;
    let down = j < rows;
    let left = i > 0;
    let right = i < cols;
    match (up, down, left, right) {
        (false, true, false, true) => box_chars::CORNER_TL,
        (false, true, true, false) => box_chars::CORNER_TR,
        (true, false, false, true) => box_chars::CORNER_BL,
        (true, false, true, false) => box_chars::CORNER_BR,
        (false, true, true, true) => box_chars::TEE_TOP,
        (true, false, true, true) => box_chars::TEE_BOTTOM,
        (true, true, false, true) => box_chars::TEE_LEFT,
        (true, true, true, false) => box_chars::TEE_RIGHT,
        // (true, true, true, true), and any other combination: a complete
        // rectangular grid always has all four directions connected in its
        // interior, so this is the remaining (and only other reachable)
        // case.
        _ => box_chars::CROSS,
    }
}

fn render_cell(cell: &Cell, x: u16, y: u16, fit: GridFit, buf: &mut Buffer, show_solution: bool) {
    match cell {
        Cell::Block => {
            let style = Style::new().bg(Color::DarkGray);
            for dy in 0..fit.cell_height {
                for dx in 0..fit.cell_width {
                    if let Some(c) = buf.cell_mut((x + dx, y + dy)) {
                        c.set_symbol(" ").set_style(style);
                    }
                }
            }
        }
        Cell::Fill(fc) => {
            if let Some(number) = fc.number {
                buf.set_stringn(
                    x,
                    y,
                    number.to_string(),
                    fit.cell_width as usize,
                    Style::new().add_modifier(Modifier::DIM),
                );
            }

            let shown = if show_solution {
                fc.solution.as_ref()
            } else {
                fc.entry.as_ref()
            };
            // Rebus squares can hold more than one character; for now we
            // just show the first letter (TODO: show full rebus text, e.g.
            // by widening the cell or cycling the display).
            let letter = shown.and_then(|s| s.chars().next());

            let mut style = Style::new().add_modifier(Modifier::BOLD);
            if fc.circled {
                style = style.fg(Color::Cyan);
            }
            if let Some(letter) = letter {
                // Center the letter horizontally, and vertically within
                // whatever rows are left below the number row.
                let letter_x = x + fit.cell_width.saturating_sub(1) / 2;
                let letter_y = y + (fit.cell_height / 2).max(1);
                buf.set_stringn(letter_x, letter_y, letter.to_string(), 1, style);
            }
        }
    }
}
