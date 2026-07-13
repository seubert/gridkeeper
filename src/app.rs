//! Application state and the main event loop.

use anyhow::Result;
use crossterm::event::{Event as CEvent, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::DefaultTerminal;

use crate::event;
use crate::puzzle::Puzzle;
use crate::ui;

/// Top-level application state.
///
/// Holds the active puzzle (if any were loaded/loadable at startup) plus
/// view state for it. Library/storage handles and solving state (cursor
/// position, current direction, actually editing entries) will grow this
/// further.
pub struct App {
    /// Set to `false` to exit the main loop on the next iteration.
    pub running: bool,
    pub puzzle: Option<Puzzle>,
    /// Set if a puzzle file was given but failed to load, so the UI can
    /// show why instead of silently falling back to the empty state.
    pub load_error: Option<String>,
    /// Whether the grid displays the solution or the solver's entries.
    /// Defaults to showing the solution since there's no entry editing yet
    /// — this is the only way to confirm a puzzle parsed correctly. Flip
    /// the default once solving input exists.
    pub show_solution: bool,
}

impl App {
    pub fn new(puzzle: Option<Puzzle>, load_error: Option<String>) -> Self {
        Self {
            running: true,
            puzzle,
            load_error,
            show_solution: true,
        }
    }

    /// Run the application until the user quits.
    pub fn run(mut self, terminal: &mut DefaultTerminal) -> Result<()> {
        while self.running {
            terminal.draw(|frame| ui::render(&self, frame))?;
            self.handle_events()?;
        }
        Ok(())
    }

    fn handle_events(&mut self) -> Result<()> {
        match event::next()? {
            Some(CEvent::Key(key)) if key.kind == KeyEventKind::Press => {
                self.handle_key(key);
            }
            _ => {}
        }
        Ok(())
    }

    fn handle_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => self.running = false,
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.running = false;
            }
            KeyCode::Tab => self.show_solution = !self.show_solution,
            _ => {}
        }
    }
}

impl Default for App {
    fn default() -> Self {
        Self::new(None, None)
    }
}
