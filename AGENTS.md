# gridkeeper

## What this is

`gridkeeper` is a terminal-based (TUI) crossword solver written in Rust. It
lets you open and solve crossword puzzle files directly in the terminal,
while also keeping a persistent local library of puzzles enriched with your
own metadata and notes.

## Core goals

1. **Solve puzzles in the terminal.** A keyboard-driven TUI for filling in a
   crossword grid: navigate cells/clues, type letters, jump between across
   and down, check/reveal, track completion, etc.
2. **Read standard puzzle formats.**
   - `.puz` (Across Lite binary format) — primary target, widely available.
   - `.ipuz` (JSON-based format) — secondary target, supported if/when
     feasible alongside `.puz`.
3. **Persist a local puzzle library with metadata**, not just raw puzzle
   files. For each stored puzzle, track:
   - Constructor / setter
   - Outlet / publication (e.g. NYT, Guardian, Times)
   - Publication date
   - User's overall rating of the puzzle
   - Free-form notes on the puzzle as a whole
   - Free-form notes per clue (e.g. explaining a tricky cryptic clue, or
     recording why an answer was wrong)
   - Solve state / progress (so puzzles can be resumed)
4. **(Future) Web scraping / fetching.** Eventually add fetchers for The
   Times (UK) and Guardian cryptic crosswords so puzzles can be pulled in
   automatically rather than only imported from local files. This is a later
   phase — the core solver and storage should be designed so a fetcher is
   just another way of producing a puzzle to hand to the storage layer, not
   a load-bearing assumption baked into the data model.

## Non-goals (for now)

- No puzzle *construction*/editing tools — this is a solver/archive, not a
  crossword editor.
- No networked multi-user features (accounts, sharing, sync) — single-user,
  local-first.
- No GUI — terminal only.

## Rough architecture (subject to change as the project develops)

- **Puzzle format parsing** — separate module(s)/crate for `.puz` and
  `.ipuz` decoding into a shared internal puzzle representation (grid,
  clues, numbering, solutions, existing metadata embedded in the file).
- **Storage layer** — local persistence (likely SQLite, TBD) for the puzzle
  library, user metadata, notes, ratings, and solve state, keyed separately
  from the raw imported puzzle data so re-imports don't clobber user notes.
- **TUI layer** — the interactive solving UI (crate TBD, e.g. `ratatui`),
  talking to the storage layer and the in-memory puzzle representation.
- **Fetchers** (future) — source-specific modules that produce puzzles for
  the storage layer, e.g. Times/Guardian cryptic scrapers.

Concrete crate choices (TUI framework, SQLite driver, HTTP/scraping stack,
project layout as single crate vs. workspace) are not yet finalized — see
`context/` for in-progress decisions and notes as they're made.

## Working in this repo

- This is an early-stage Rust project (see `Cargo.toml` for current
  dependencies, which may be minimal/placeholder while the design settles).
- `context/` holds working notes for whoever (human or agent) is developing
  this — decisions, open questions, TODOs. It's gitignored; treat it as a
  scratchpad, not documentation of record. Durable decisions that matter to
  future readers should eventually be reflected here in AGENTS.md or in
  proper doc comments/README content, not left stranded only in `context/`.
