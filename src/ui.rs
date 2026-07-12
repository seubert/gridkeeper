//! Rendering. Kept separate from [`crate::app`] so app logic stays
//! independent of ratatui's `Frame`/widget types.

use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Layout};
use ratatui::style::{Modifier, Style};
use ratatui::text::Line;
use ratatui::widgets::{Block, Borders, Paragraph};

use crate::app::App;

pub fn render(_app: &App, frame: &mut Frame) {
    let [header, body] =
        Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).areas(frame.area());

    frame.render_widget(
        Line::from("gridkeeper").style(Style::new().add_modifier(Modifier::BOLD)),
        header,
    );

    let placeholder = Paragraph::new("No puzzle loaded.\n\nPress 'q' to quit.")
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::ALL).title("gridkeeper"));
    frame.render_widget(placeholder, body);
}
