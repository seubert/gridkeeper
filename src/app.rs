//! Application state and the main event loop.

use anyhow::Result;
use crossterm::event::{Event as CEvent, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::DefaultTerminal;

use crate::event;
use crate::ui;

/// Top-level application state.
///
/// Currently just enough to run a loop and quit cleanly. This will grow to
/// hold the active puzzle, library/storage handles, and solving state
/// (cursor position, current direction, etc.) as those pieces land.
pub struct App {
    /// Set to `false` to exit the main loop on the next iteration.
    pub running: bool,
}

impl App {
    pub fn new() -> Self {
        Self { running: true }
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
            _ => {}
        }
    }
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}
