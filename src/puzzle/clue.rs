//! Clue types.

/// Across or down. (Some variant puzzles have other directions; we can
/// extend this later if a format we support needs it.)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Direction {
    Across,
    Down,
}

/// Identifies a clue by its grid number and direction, e.g. "12 Across".
/// Used both to reference clues and as a stable key for per-clue user notes
/// in the library layer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ClueNumber {
    pub number: u32,
    pub direction: Direction,
}

/// A single clue.
#[derive(Debug, Clone)]
pub struct Clue {
    pub id: ClueNumber,
    pub text: String,
    /// Length/enumeration if known (e.g. cryptic "(4,3)"). Optional because
    /// not every format/clue carries it explicitly.
    pub enumeration: Option<String>,
}
