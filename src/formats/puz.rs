//! `.puz` (Across Lite binary format) parser.
//!
//! TODO: implement. The `.puz` format is a well-documented binary layout:
//! a header (checksums, width/height, clue count), the solution grid, the
//! player-state grid, then NUL-terminated strings for title/author/
//! copyright/clues/notes, followed by optional extra sections (GEXT for
//! circled/shaded squares, RUSR/RTBL for rebus, LTIM for timer, etc.).
//!
//! Reference: <https://github.com/alexdej/puzpy> and the format spec at
//! <https://code.google.com/archive/p/puz/wikis/FileFormat.wiki>.
//! Consider whether to hand-roll this or lean on an existing crate.

use anyhow::{Result, bail};

use crate::puzzle::Puzzle;

pub fn parse(_bytes: &[u8]) -> Result<Puzzle> {
    bail!(".puz parsing not yet implemented")
}
