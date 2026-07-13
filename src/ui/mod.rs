//! Rendering. Kept separate from [`crate::app`] so app logic stays
//! independent of ratatui's `Frame`/widget types.

mod grid;

use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::Line;
use ratatui::widgets::{Block, Borders, List, Paragraph};

use crate::app::App;
use crate::puzzle::Direction;
use grid::GridView;

pub fn render(app: &App, frame: &mut Frame) {
    let [header, body, footer] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(0),
        Constraint::Length(1),
    ])
    .areas(frame.area());

    render_header(app, frame, header);
    render_footer(app, frame, footer);

    match (&app.puzzle, &app.load_error) {
        (Some(puzzle), _) => render_puzzle(app, puzzle, frame, body),
        (None, Some(err)) => render_message(frame, body, &format!("Failed to load puzzle:\n{err}")),
        (None, None) => render_message(frame, body, "No puzzle loaded.\n\nPress 'q' to quit."),
    }
}

fn render_header(app: &App, frame: &mut Frame, area: Rect) {
    let text = match &app.puzzle {
        Some(p) => {
            let author = p.author.as_deref().unwrap_or("unknown");
            format!("gridkeeper \u{2014} {} ({author})", p.title)
        }
        None => "gridkeeper".to_string(),
    };
    frame.render_widget(
        Line::from(text).style(Style::new().add_modifier(Modifier::BOLD)),
        area,
    );
}

fn render_footer(app: &App, frame: &mut Frame, area: Rect) {
    let mode = if app.show_solution {
        "solution"
    } else {
        "entry"
    };
    let text = format!("q/Esc quit  \u{b7}  Tab toggle solution/entry (currently: {mode})");
    frame.render_widget(
        Line::from(text).style(Style::new().add_modifier(Modifier::DIM)),
        area,
    );
}

fn render_message(frame: &mut Frame, area: Rect, message: &str) {
    let placeholder = Paragraph::new(message)
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::ALL).title("gridkeeper"));
    frame.render_widget(placeholder, area);
}

/// Never squeeze the clue-list panel narrower than this, even on a huge
/// grid, so clue text stays reasonably readable.
const MIN_CLUES_WIDTH: u16 = 28;

fn render_puzzle(app: &App, puzzle: &crate::puzzle::Puzzle, frame: &mut Frame, area: Rect) {
    let avail_w = area.width.saturating_sub(MIN_CLUES_WIDTH);
    let avail_h = area.height;
    let fit = GridView::fit(&puzzle.grid, (avail_w, avail_h));

    let grid_col_width = match fit {
        Some(f) => f.total_width,
        None => {
            let (min_w, _) = GridView::minimum_footprint(&puzzle.grid);
            min_w.min(area.width)
        }
    };

    let [grid_col, clues_col] = Layout::horizontal([
        Constraint::Length(grid_col_width),
        Constraint::Min(MIN_CLUES_WIDTH),
    ])
    .areas(area);

    // `GridView` draws its own full border (see `ui/grid.rs`), so there's
    // no separate wrapping `Block` here — the puzzle title is already shown
    // in the header.
    match fit {
        Some(fit) => {
            // The column is sized to fit exactly, but center anyway so any
            // rounding slack (or a future non-exact split) doesn't leave
            // the grid hugging one corner.
            let target = centered_rect(grid_col, fit.total_width, fit.total_height);
            frame.render_widget(
                GridView {
                    grid: &puzzle.grid,
                    show_solution: app.show_solution,
                    fit,
                },
                target,
            );
        }
        None => render_message(frame, grid_col, "(terminal too small for this grid)"),
    }

    render_clue_lists(puzzle, frame, clues_col);
}

/// The largest `width x height` rect centered within `area` (clamped to fit
/// if `area` is smaller than requested).
fn centered_rect(area: Rect, width: u16, height: u16) -> Rect {
    let width = width.min(area.width);
    let height = height.min(area.height);
    Rect {
        x: area.x + (area.width - width) / 2,
        y: area.y + (area.height - height) / 2,
        width,
        height,
    }
}

fn render_clue_lists(puzzle: &crate::puzzle::Puzzle, frame: &mut Frame, area: Rect) {
    let [across_area, down_area] =
        Layout::vertical([Constraint::Percentage(50), Constraint::Percentage(50)]).areas(area);

    let across: Vec<String> = puzzle
        .clues
        .iter()
        .filter(|c| c.id.direction == Direction::Across)
        .map(|c| format!("{}. {}", c.id.number, c.text))
        .collect();
    let down: Vec<String> = puzzle
        .clues
        .iter()
        .filter(|c| c.id.direction == Direction::Down)
        .map(|c| format!("{}. {}", c.id.number, c.text))
        .collect();

    frame.render_widget(
        List::new(across).block(Block::default().borders(Borders::ALL).title("Across")),
        across_area,
    );
    frame.render_widget(
        List::new(down).block(Block::default().borders(Borders::ALL).title("Down")),
        down_area,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    use crate::app::App;
    use crate::puzzle::{Cell, Clue, ClueNumber, Direction, FillCell, Grid, Puzzle};

    /// A tiny self-contained puzzle (no file I/O) for exercising rendering:
    /// same 3x3 "CAT"/"TAR" shape used in the `.puz` parser tests.
    fn sample_puzzle() -> Puzzle {
        let fill = |letter: &str, number: Option<u32>| {
            Cell::Fill(FillCell {
                solution: Some(letter.to_string()),
                entry: None,
                number,
                circled: false,
                shaded: false,
            })
        };
        let grid = Grid::new(
            3,
            3,
            vec![
                fill("C", Some(1)),
                fill("A", None),
                fill("T", Some(2)),
                Cell::Block,
                Cell::Block,
                fill("A", None),
                Cell::Block,
                Cell::Block,
                fill("R", None),
            ],
        );
        Puzzle {
            title: "Sample".to_string(),
            author: Some("Tester".to_string()),
            copyright: None,
            notes: None,
            grid,
            clues: vec![
                Clue {
                    id: ClueNumber {
                        number: 1,
                        direction: Direction::Across,
                    },
                    text: "Feline".to_string(),
                    enumeration: None,
                },
                Clue {
                    id: ClueNumber {
                        number: 2,
                        direction: Direction::Down,
                    },
                    text: "Sticky stuff".to_string(),
                    enumeration: None,
                },
            ],
            scrambled: false,
        }
    }

    #[test]
    fn renders_a_puzzle_without_panicking() {
        let app = App::new(Some(sample_puzzle()), None);
        let backend = TestBackend::new(80, 24);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|frame| render(&app, frame)).unwrap();

        let content: String = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert!(content.contains("Sample"));
        assert!(content.contains("Feline"));
        assert!(content.contains("Sticky stuff"));
    }

    #[test]
    fn renders_placeholder_with_no_puzzle() {
        let app = App::new(None, None);
        let backend = TestBackend::new(60, 20);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|frame| render(&app, frame)).unwrap();
    }

    #[test]
    fn renders_load_error_message() {
        let app = App::new(None, Some("boom".to_string()));
        let backend = TestBackend::new(60, 20);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|frame| render(&app, frame)).unwrap();
        let content: String = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert!(content.contains("boom"));
    }
}
