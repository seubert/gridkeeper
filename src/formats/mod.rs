//! Puzzle file format parsing.
//!
//! Each supported format decodes into the shared [`crate::puzzle::Puzzle`]
//! representation. `.puz` (Across Lite binary) is the primary target;
//! `.ipuz` (JSON) is secondary.

pub mod ipuz;
pub mod puz;

use std::path::Path;

use anyhow::{Result, bail};

use crate::puzzle::Puzzle;

/// A puzzle file format we can read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Puz,
    Ipuz,
}

impl Format {
    /// Guess the format from a file extension. Content sniffing (e.g. the
    /// `.puz` magic string, or leading `{` for ipuz JSON) can be added later
    /// for files with wrong/missing extensions.
    pub fn from_path(path: &Path) -> Option<Format> {
        match path.extension().and_then(|e| e.to_str()) {
            Some(ext) if ext.eq_ignore_ascii_case("puz") => Some(Format::Puz),
            Some(ext) if ext.eq_ignore_ascii_case("ipuz") => Some(Format::Ipuz),
            _ => None,
        }
    }
}

/// Load a puzzle from a file, dispatching on the detected format.
pub fn load(path: &Path) -> Result<Puzzle> {
    let bytes = std::fs::read(path)?;
    match Format::from_path(path) {
        Some(Format::Puz) => puz::parse(&bytes),
        Some(Format::Ipuz) => ipuz::parse(&bytes),
        None => bail!("could not determine puzzle format for {}", path.display()),
    }
}
