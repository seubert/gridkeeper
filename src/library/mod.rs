//! The puzzle library: user-owned metadata layered on top of parsed
//! puzzles.
//!
//! This is deliberately separate from [`crate::puzzle`], which holds only
//! what's in the puzzle file. Everything here — rating, notes (per-puzzle
//! and per-clue), the outlet/constructor/date the user attributes the
//! puzzle to, and solve progress — is data the user creates and must
//! survive re-importing the same puzzle file.

use std::collections::HashMap;

use crate::puzzle::ClueNumber;

/// Where a puzzle came from and who made it, as tracked by the user. These
/// may duplicate or override fields embedded in the puzzle file.
#[derive(Debug, Clone, Default)]
pub struct Provenance {
    /// Constructor / setter (e.g. cryptic setter pseudonym).
    pub constructor: Option<String>,
    /// Publication / outlet (e.g. "The Guardian", "The Times", "NYT").
    pub outlet: Option<String>,
    /// Publication date. Stored as an ISO-8601 string for now to avoid
    /// committing to a date library; revisit (e.g. `time`/`chrono`) when we
    /// need real date handling for sorting/scraping.
    pub date: Option<String>,
}

/// User rating for a puzzle. A simple star scale; range/validation TBD.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rating(pub u8);

/// Free-form user notes attached to a puzzle.
#[derive(Debug, Clone, Default)]
pub struct Notes {
    /// A note on the puzzle as a whole.
    pub overall: Option<String>,
    /// Notes keyed by clue, e.g. an explanation of a tricky cryptic clue.
    pub per_clue: HashMap<ClueNumber, String>,
}

/// How far along a puzzle is. The actual filled-in grid lives with the
/// puzzle representation; this is the library-level summary/status used for
/// listing and resuming.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SolveStatus {
    #[default]
    Unstarted,
    InProgress,
    Solved,
}

/// A single entry in the user's library: the parsed puzzle plus all the
/// user-owned metadata around it.
///
/// Note this currently embeds the [`Puzzle`](crate::puzzle::Puzzle) by
/// value. When storage lands we may split the stored record (metadata +
/// entry state) from the on-demand-parsed puzzle content; leaving as-is
/// until the storage schema forces the question.
#[derive(Debug, Clone)]
pub struct LibraryEntry {
    pub provenance: Provenance,
    pub rating: Option<Rating>,
    pub notes: Notes,
    pub status: SolveStatus,
}
