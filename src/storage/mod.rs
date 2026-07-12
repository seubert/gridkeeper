//! Persistence for the puzzle library.
//!
//! TODO: choose and implement a backend. Leading candidate is SQLite (via
//! `rusqlite`) for queryable metadata (filter/sort by outlet, constructor,
//! date, rating, solve status) plus storage of raw puzzle bytes and solve
//! state. The [`Store`] trait keeps the rest of the app decoupled from that
//! choice so we can start with something trivial (or in-memory) and swap it
//! out.

use anyhow::Result;

use crate::library::LibraryEntry;

/// Abstract persistence interface for the library. Intentionally minimal
/// while the schema and query needs are still being worked out.
pub trait Store {
    /// Persist (insert or update) a library entry.
    fn upsert(&mut self, entry: &LibraryEntry) -> Result<()>;

    /// List all entries, for the library browse screen.
    fn list(&self) -> Result<Vec<LibraryEntry>>;
}
