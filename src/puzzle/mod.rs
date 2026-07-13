//! The core in-memory puzzle representation.
//!
//! This is the shared model that both `.puz` and `.ipuz` parsers (see
//! [`crate::formats`]) produce, and that the TUI solving screen and storage
//! layer operate on. It holds puzzle *content* (grid, clues, and whatever
//! metadata is embedded in the file itself) — not the user's library
//! metadata (rating, notes, outlet, etc.), which lives in
//! [`crate::library`] and is kept separate so re-importing a puzzle file
//! never clobbers user data.

pub mod clue;
pub mod grid;

pub use clue::{Clue, ClueNumber, Direction};
pub use grid::{Cell, FillCell, Grid, NumberedCell};

/// A fully parsed crossword puzzle: grid, clues, and any metadata embedded
/// in the source file (as opposed to metadata the user adds locally).
#[derive(Debug, Clone)]
pub struct Puzzle {
    pub title: String,
    /// Constructor/setter as recorded in the file, if any. The library may
    /// also track its own constructor field, which takes precedence for
    /// display/search purposes.
    pub author: Option<String>,
    pub copyright: Option<String>,
    /// Notes embedded in the puzzle file itself (distinct from user notes
    /// stored in the library).
    pub notes: Option<String>,
    pub grid: Grid,
    pub clues: Vec<Clue>,
    /// Whether the puzzle solution is scrambled/locked (a `.puz` "contest"
    /// puzzle). If true, `Cell::solution` fields hold the *scrambled*
    /// bytes, not real letters — unscrambling is not yet implemented, so
    /// these puzzles can be loaded but not solution-checked.
    pub scrambled: bool,
}
