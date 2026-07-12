// Scaffold stage: many types/APIs are defined ahead of their first use.
#![allow(dead_code, unused_imports)]

mod app;
mod event;
mod formats;
mod library;
mod puzzle;
mod storage;
mod ui;

use anyhow::Result;
use app::App;

fn main() -> Result<()> {
    let mut terminal = ratatui::init();
    let result = App::new().run(&mut terminal);
    ratatui::restore();
    result
}
