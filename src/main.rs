// Scaffold stage: many types/APIs are defined ahead of their first use.
#![allow(dead_code, unused_imports)]

mod app;
mod event;
mod formats;
mod library;
mod puzzle;
mod storage;
mod ui;

use std::path::PathBuf;

use anyhow::Result;
use app::App;

fn main() -> Result<()> {
    let (puzzle, load_error) = match std::env::args_os().nth(1).map(PathBuf::from) {
        Some(path) => match formats::load(&path) {
            Ok(puzzle) => (Some(puzzle), None),
            Err(e) => (None, Some(format!("{e:#}"))),
        },
        None => (None, None),
    };

    let mut terminal = ratatui::init();
    let result = App::new(puzzle, load_error).run(&mut terminal);
    ratatui::restore();
    result
}
