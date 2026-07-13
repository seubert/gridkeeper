//! `.puz` (Across Lite binary format) parser.
//!
//! Reference: <https://gist.github.com/coolreader18/e320113e6a3a818f23a1b15e46ba83ca>
//! (a cleaned-up mirror of the original, now-defunct FileFormat.wiki), which
//! documents the header, solution/state grids, string section, checksums,
//! and known extra sections. Extra sections we make use of:
//!
//! - `GRBS`/`RTBL` — rebus squares and their multi-character solutions.
//! - `GEXT` — per-square flags; we use the 0x80 "circled" bit.
//! - `RUSR` — user-entered rebus fill (full text, vs. the single-character
//!   fill stored in the main state grid for rebus squares).
//!
//! `LTIM` (timer) is parsed only far enough to skip over it; solve-timer
//! support can read it properly later if we want to preserve it.

use std::collections::HashMap;

use anyhow::{Context, Result, bail};

use crate::puzzle::{Cell, Clue, ClueNumber, Direction, FillCell, Grid, Puzzle};

const MAGIC: &[u8] = b"ACROSS&DOWN\0";
const HEADER_LEN: usize = 0x34;

pub fn parse(bytes: &[u8]) -> Result<Puzzle> {
    if bytes.len() < HEADER_LEN {
        bail!(
            ".puz file is too short to contain a header ({} bytes)",
            bytes.len()
        );
    }
    if &bytes[0x02..0x0E] != MAGIC {
        bail!(".puz file magic string not found; not a valid .puz file");
    }

    let width = bytes[0x2C] as usize;
    let height = bytes[0x2D] as usize;
    let num_clues = read_u16(bytes, 0x2E) as usize;
    let scrambled_tag = read_u16(bytes, 0x32);

    let cell_count = width * height;
    let solution_start = HEADER_LEN;
    let solution_end = solution_start + cell_count;
    let state_end = solution_end + cell_count;

    if bytes.len() < state_end {
        bail!(
            ".puz file is too short for its {width}x{height} grid (need {state_end} bytes, have {})",
            bytes.len()
        );
    }

    verify_cib_checksum(bytes)?;

    let solution = &bytes[solution_start..solution_end];
    let state = &bytes[solution_end..state_end];

    let mut pos = state_end;
    let title = read_cstring(bytes, &mut pos);
    let author = read_cstring(bytes, &mut pos);
    let copyright = read_cstring(bytes, &mut pos);

    let mut clue_texts = Vec::with_capacity(num_clues);
    for _ in 0..num_clues {
        clue_texts.push(read_cstring(bytes, &mut pos));
    }

    let notes = read_cstring(bytes, &mut pos);

    verify_primary_checksum(
        bytes,
        solution,
        state,
        &title,
        &author,
        &copyright,
        &clue_texts,
        &notes,
    )?;

    let extras = read_extra_sections(bytes, pos, cell_count);

    let mut grid = build_grid(width, height, solution, state, &extras);
    let numbered = grid.assign_numbers();

    let mut clue_iter = clue_texts.into_iter();
    let mut clues = Vec::new();
    for nc in &numbered {
        if nc.starts_across {
            let text = clue_iter
                .next()
                .context("puz file has fewer clues than the grid needs (across)")?;
            clues.push(Clue {
                id: ClueNumber {
                    number: nc.number,
                    direction: Direction::Across,
                },
                text,
                enumeration: None,
            });
        }
        if nc.starts_down {
            let text = clue_iter
                .next()
                .context("puz file has fewer clues than the grid needs (down)")?;
            clues.push(Clue {
                id: ClueNumber {
                    number: nc.number,
                    direction: Direction::Down,
                },
                text,
                enumeration: None,
            });
        }
    }

    let (title, embedded_note) = split_embedded_note(title);
    let notes = merge_notes(none_if_empty(notes), embedded_note);

    Ok(Puzzle {
        title,
        author: none_if_empty(author),
        copyright: none_if_empty(copyright),
        notes,
        grid,
        clues,
        scrambled: scrambled_tag != 0,
    })
}

/// Rebus/circled/user-rebus data pulled from a puzzle's extra sections, all
/// optional since most puzzles have none of them.
#[derive(Default)]
struct Extras {
    /// One byte per cell: 0 = not a rebus, `1+n` = rebus keyed by `n` in `rtbl`.
    grbs: Option<Vec<u8>>,
    /// Rebus key -> full solution string.
    rtbl: HashMap<u8, String>,
    /// One byte per cell: bitmask, 0x80 = circled.
    gext: Option<Vec<u8>>,
    /// One entry per cell: full user-entered rebus fill (empty = none/n-a).
    rusr: Option<Vec<String>>,
}

fn build_grid(width: usize, height: usize, solution: &[u8], state: &[u8], extras: &Extras) -> Grid {
    let mut cells = Vec::with_capacity(width * height);
    for i in 0..(width * height) {
        if solution[i] == b'.' {
            cells.push(Cell::Block);
            continue;
        }

        let mut solution_str = (solution[i] as char).to_string();
        if let Some(grbs) = &extras.grbs {
            let code = grbs[i];
            if code != 0
                && let Some(rebus) = extras.rtbl.get(&(code - 1))
            {
                solution_str = rebus.clone();
            }
        }

        let mut entry = if state[i] == b'-' {
            None
        } else {
            Some((state[i] as char).to_string())
        };
        if let Some(rusr) = &extras.rusr
            && let Some(full) = rusr.get(i)
            && !full.is_empty()
        {
            entry = Some(full.clone());
        }

        let circled = extras.gext.as_ref().is_some_and(|g| g[i] & 0x80 != 0);

        cells.push(Cell::Fill(FillCell {
            solution: Some(solution_str),
            entry,
            number: None,
            circled,
            shaded: false,
        }));
    }
    Grid::new(width, height, cells)
}

fn read_extra_sections(bytes: &[u8], mut pos: usize, cell_count: usize) -> Extras {
    let mut extras = Extras::default();

    // Each section is: 4-byte name, u16 length, u16 checksum, `length`
    // bytes of data, then a single NUL terminator.
    while pos + 8 <= bytes.len() {
        let name = &bytes[pos..pos + 4];
        let len = read_u16(bytes, pos + 4) as usize;
        let data_start = pos + 8;
        let data_end = data_start + len;
        if data_end > bytes.len() {
            break; // truncated trailing data; stop rather than error out
        }
        let data = &bytes[data_start..data_end];

        match name {
            b"GRBS" if data.len() == cell_count => extras.grbs = Some(data.to_vec()),
            b"RTBL" => extras.rtbl = parse_rtbl(data),
            b"GEXT" if data.len() == cell_count => extras.gext = Some(data.to_vec()),
            b"RUSR" => extras.rusr = Some(parse_nul_separated(data)),
            _ => {} // LTIM and anything unrecognized: skip
        }

        pos = data_end + 1;
    }

    extras
}

fn parse_rtbl(data: &[u8]) -> HashMap<u8, String> {
    let text = latin1_to_string(data);
    let mut map = HashMap::new();
    for entry in text.split(';') {
        let entry = entry.trim();
        if entry.is_empty() {
            continue;
        }
        if let Some((key, value)) = entry.split_once(':')
            && let Ok(key) = key.trim().parse::<u8>()
        {
            map.insert(key, value.to_string());
        }
    }
    map
}

fn parse_nul_separated(data: &[u8]) -> Vec<String> {
    data.split(|&b| b == 0).map(latin1_to_string).collect()
}

/// Some NYT `.puz` files pack a "NOTE:"/"Note:" annotation onto the end of
/// the title, separated by a space, instead of using the dedicated notes
/// field. Split it back out so `title` and `notes` are both usable on their
/// own.
fn split_embedded_note(title: String) -> (String, Option<String>) {
    for marker in [" NOTE:", " Note:"] {
        if let Some(idx) = title.find(marker) {
            let note = title[idx + 1..].to_string();
            let title = title[..idx].trim_end().to_string();
            return (title, Some(note));
        }
    }
    (title, None)
}

fn merge_notes(notes: Option<String>, embedded: Option<String>) -> Option<String> {
    match (notes, embedded) {
        (Some(a), Some(b)) => Some(format!("{a}\n\n{b}")),
        (Some(a), None) => Some(a),
        (None, Some(b)) => Some(b),
        (None, None) => None,
    }
}

fn none_if_empty(s: String) -> Option<String> {
    if s.is_empty() { None } else { Some(s) }
}

fn read_u16(bytes: &[u8], offset: usize) -> u16 {
    u16::from_le_bytes([bytes[offset], bytes[offset + 1]])
}

/// Reads a NUL-terminated, Latin-1 (ISO-8859-1) encoded string starting at
/// `*pos`, advancing `*pos` past the terminator. Tolerant of a missing
/// terminator at EOF (some tools omit the final trailing NUL).
fn read_cstring(bytes: &[u8], pos: &mut usize) -> String {
    let start = *pos;
    if start >= bytes.len() {
        return String::new();
    }
    let end = bytes[start..]
        .iter()
        .position(|&b| b == 0)
        .map(|i| start + i)
        .unwrap_or(bytes.len());
    let s = latin1_to_string(&bytes[start..end]);
    *pos = if end < bytes.len() { end + 1 } else { end };
    s
}

/// Latin-1 code points map 1:1 onto the first 256 Unicode code points, so
/// this is a lossless decode with no external dependency needed.
fn latin1_to_string(bytes: &[u8]) -> String {
    bytes.iter().map(|&b| b as char).collect()
}

/// Inverse of [`latin1_to_string`]; safe because we only ever call it on
/// strings that originated from Latin-1 bytes (code points 0..=255).
fn to_latin1_bytes(s: &str) -> Vec<u8> {
    s.chars().map(|c| c as u32 as u8).collect()
}

/// The `.puz` checksum routine: a CRC-16 variant. See module docs for the
/// spec reference; this is a direct transcription of the documented C code.
fn cksum_region(data: &[u8], seed: u16) -> u16 {
    let mut cksum = seed;
    for &byte in data {
        cksum = if cksum & 1 != 0 {
            (cksum >> 1).wrapping_add(0x8000)
        } else {
            cksum >> 1
        };
        cksum = cksum.wrapping_add(byte as u16);
    }
    cksum
}

/// Like [`cksum_region`], but for a NUL-terminated string field: included in
/// the checksum (with its terminator) only if non-empty, matching the
/// `if (strlen(x) > 0)` guards in the reference algorithm.
fn cksum_cstr(s: &str, seed: u16) -> u16 {
    if s.is_empty() {
        return seed;
    }
    let mut bytes = to_latin1_bytes(s);
    bytes.push(0);
    cksum_region(&bytes, seed)
}

fn verify_cib_checksum(bytes: &[u8]) -> Result<()> {
    let expected = read_u16(bytes, 0x0E);
    let actual = cksum_region(&bytes[0x2C..0x2C + 8], 0);
    if expected != actual {
        bail!(
            "puz header (CIB) checksum mismatch: expected {expected:#06x}, got {actual:#06x} \u{2014} file may be corrupted or not a valid .puz"
        );
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn verify_primary_checksum(
    bytes: &[u8],
    solution: &[u8],
    state: &[u8],
    title: &str,
    author: &str,
    copyright: &str,
    clues: &[String],
    notes: &str,
) -> Result<()> {
    let cib = cksum_region(&bytes[0x2C..0x2C + 8], 0);
    let mut cksum = cib;
    cksum = cksum_region(solution, cksum);
    cksum = cksum_region(state, cksum);
    cksum = cksum_cstr(title, cksum);
    cksum = cksum_cstr(author, cksum);
    cksum = cksum_cstr(copyright, cksum);
    for clue in clues {
        cksum = cksum_region(&to_latin1_bytes(clue), cksum);
    }
    cksum = cksum_cstr(notes, cksum);

    let expected = read_u16(bytes, 0x00);
    if expected != cksum {
        bail!(
            "puz overall checksum mismatch: expected {expected:#06x}, got {cksum:#06x} \u{2014} file may be corrupted or not a valid .puz"
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cksum_region_matches_hand_computed_values() {
        // Single byte: seed 0 is even, shift right (stays 0), add byte.
        assert_eq!(cksum_region(&[0x41], 0), 0x41);
        // Two bytes: second step's seed (0x41) is odd, so
        // (0x41 >> 1) + 0x8000 = 0x8020, then + 0x42 = 0x8062.
        assert_eq!(cksum_region(&[0x41, 0x42], 0), 0x8062);
    }

    /// Builds a minimal, checksum-valid `.puz` byte buffer for the 3x3
    /// example from the format spec:
    /// ```text
    /// C A T
    /// # # A
    /// # # R
    /// ```
    /// i.e. "CAT" across at 1, "TAR" down at 2.
    fn build_sample_puz(
        title: &str,
        author: &str,
        copyright: &str,
        clues: &[&str],
        notes: &str,
    ) -> Vec<u8> {
        let width = 3u8;
        let height = 3u8;
        let solution = b"CAT..A..R";
        let state = b"---..-..-";
        let clues: Vec<String> = clues.iter().map(|s| s.to_string()).collect();

        let mut buf = vec![0u8; HEADER_LEN];
        buf[0x02..0x0E].copy_from_slice(MAGIC);
        buf[0x18..0x1C].copy_from_slice(b"1.2\0");
        buf[0x2C] = width;
        buf[0x2D] = height;
        buf[0x2E..0x30].copy_from_slice(&(clues.len() as u16).to_le_bytes());
        // scrambled tag (0x32..0x34) left at 0 (unscrambled).

        buf.extend_from_slice(solution);
        buf.extend_from_slice(state);
        for s in [title, author, copyright] {
            buf.extend_from_slice(to_latin1_bytes(s).as_slice());
            buf.push(0);
        }
        for s in &clues {
            buf.extend_from_slice(to_latin1_bytes(s).as_slice());
            buf.push(0);
        }
        buf.extend_from_slice(to_latin1_bytes(notes).as_slice());
        buf.push(0);

        let cib = cksum_region(&buf[0x2C..0x2C + 8], 0);
        buf[0x0E..0x10].copy_from_slice(&cib.to_le_bytes());

        let mut overall = cib;
        overall = cksum_region(solution, overall);
        overall = cksum_region(state, overall);
        overall = cksum_cstr(title, overall);
        overall = cksum_cstr(author, overall);
        overall = cksum_cstr(copyright, overall);
        for s in &clues {
            overall = cksum_region(&to_latin1_bytes(s), overall);
        }
        overall = cksum_cstr(notes, overall);
        buf[0x00..0x02].copy_from_slice(&overall.to_le_bytes());

        buf
    }

    #[test]
    fn parses_minimal_grid_and_clues() {
        let bytes = build_sample_puz(
            "Test Puzzle",
            "Tester",
            "(c) 2024",
            &["Feline", "Sticky stuff"],
            "",
        );
        let puzzle = parse(&bytes).expect("valid sample puz should parse");

        assert_eq!(puzzle.title, "Test Puzzle");
        assert_eq!(puzzle.author.as_deref(), Some("Tester"));
        assert_eq!(puzzle.copyright.as_deref(), Some("(c) 2024"));
        assert_eq!(puzzle.notes, None);
        assert!(!puzzle.scrambled);

        assert_eq!(puzzle.grid.width, 3);
        assert_eq!(puzzle.grid.height, 3);
        assert_eq!(puzzle.grid.get(1, 0), Some(&Cell::Block));

        match puzzle.grid.get(0, 0) {
            Some(Cell::Fill(fc)) => {
                assert_eq!(fc.solution.as_deref(), Some("C"));
                assert_eq!(fc.number, Some(1));
                assert_eq!(fc.entry, None);
            }
            other => panic!("expected fill cell at (0,0), got {other:?}"),
        }

        assert_eq!(puzzle.clues.len(), 2);
        assert_eq!(puzzle.clues[0].id.number, 1);
        assert_eq!(puzzle.clues[0].id.direction, Direction::Across);
        assert_eq!(puzzle.clues[0].text, "Feline");
        assert_eq!(puzzle.clues[1].id.number, 2);
        assert_eq!(puzzle.clues[1].id.direction, Direction::Down);
        assert_eq!(puzzle.clues[1].text, "Sticky stuff");
    }

    #[test]
    fn splits_embedded_note_from_title() {
        let bytes = build_sample_puz("Fun Puzzle NOTE: solve carefully", "", "", &["A", "B"], "");
        let puzzle = parse(&bytes).unwrap();
        assert_eq!(puzzle.title, "Fun Puzzle");
        assert_eq!(puzzle.notes.as_deref(), Some("NOTE: solve carefully"));
    }

    #[test]
    fn rejects_corrupted_checksum() {
        let mut bytes = build_sample_puz("Test", "", "", &["A", "B"], "");
        // Flip a byte in the solution grid without updating checksums.
        bytes[HEADER_LEN] = b'X';
        let err = parse(&bytes).unwrap_err();
        assert!(err.to_string().contains("checksum mismatch"));
    }

    #[test]
    fn rejects_bad_magic() {
        let mut bytes = build_sample_puz("Test", "", "", &["A", "B"], "");
        bytes[0x02] = b'X';
        let err = parse(&bytes).unwrap_err();
        assert!(err.to_string().contains("magic string"));
    }
}
