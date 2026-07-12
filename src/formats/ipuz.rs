//! `.ipuz` (JSON-based open puzzle format) parser.
//!
//! TODO: implement. `.ipuz` is JSON with a `version`/`kind` discriminator;
//! we care about the crossword kind
//! (`http://ipuz.org/crossword#1`). Will likely want `serde`/`serde_json`
//! to deserialize.
//!
//! Reference: <http://www.ipuz.org/>.

use anyhow::{Result, bail};

use crate::puzzle::Puzzle;

pub fn parse(_bytes: &[u8]) -> Result<Puzzle> {
    bail!(".ipuz parsing not yet implemented")
}
