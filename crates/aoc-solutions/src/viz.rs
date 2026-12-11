//! Reusable `ratatui` rendering for [`CharTable`] grids.
//!
//! A day's visualizer decides *what* each cell looks like; this module decides
//! *where* the grid goes and turns the per-cell decision into widgets. It is
//! pure rendering: no error type, no terminal ownership, no state.
//!
//! ```ignore
//! use aoc_core::table::TableIdx;
//! use ratatui::style::{Color, Style};
//!
//! fn draw(&self, frame: &mut ratatui::Frame<'_>) {
//!     let area = frame.area();
//!     aoc_solutions::viz::draw_char_table(frame, area, &self.table, |idx, ch| {
//!         (ch, Style::default().fg(Color::Green))
//!     });
//! }
//! ```

use aoc_core::table::{CharTable, TableIdx};
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use ratatui::Frame;

/// Draws `table` into `area`, centered, one terminal cell per grid entry.
///
/// `style_cell` maps a grid position and its character to the character to
/// paint and the style to paint it with, so a day can highlight a player, a
/// trail, or anything else without this module knowing about it.
///
/// Every grid entry is assumed to occupy exactly one terminal column, and a grid
/// larger than `area` is **clipped**: the top-left subgrid that fits is drawn,
/// so an oversized map still shows its corner instead of a blank screen.
/// Nothing is drawn when `area` is zero-sized.
pub fn draw_char_table<F>(frame: &mut Frame<'_>, area: Rect, table: &CharTable, style_cell: F)
where
    F: Fn(TableIdx, char) -> (char, Style),
{
    let (rows, cols) = (table.nrows(), table.ncols());
    if rows == 0 || cols == 0 {
        return;
    }
    // Clip instead of giving up: a `u16::try_from` failure means the grid is
    // larger than any terminal could express, which clips to the whole area.
    let width = u16::try_from(cols).map_or(area.width, |n| n.min(area.width));
    let height = u16::try_from(rows).map_or(area.height, |n| n.min(area.height));
    let Some(target) = centered(area, width, height) else {
        return;
    };

    let lines = table
        .rows()
        .into_iter()
        .take(usize::from(height))
        .enumerate()
        .map(|(row, cells)| {
            let spans = cells
                .iter()
                .take(usize::from(width))
                .enumerate()
                .map(|(col, &ch)| {
                    let (ch, style) = style_cell(TableIdx { x: col, y: row }, ch);
                    Span::styled(ch.to_string(), style)
                })
                .collect::<Vec<_>>();
            Line::from(spans)
        })
        .collect::<Vec<_>>();

    frame.render_widget(Paragraph::new(lines), target);
}

/// The largest `width` × `height` rectangle centered in `area`.
///
/// Returns `None` when `area` is too small to hold it.
#[must_use]
pub fn centered(area: Rect, width: u16, height: u16) -> Option<Rect> {
    if area.width == 0 || area.height == 0 || width == 0 || height == 0 {
        return None;
    }
    if width > area.width || height > area.height {
        return None;
    }
    Some(Rect {
        x: area.x + (area.width - width) / 2,
        y: area.y + (area.height - height) / 2,
        width,
        height,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use aoc_core::table::parse_char_table;
    use ratatui::backend::TestBackend;
    use ratatui::style::Modifier;
    use ratatui::Terminal;

    #[test]
    fn centered_odd_margin_is_biased_left_and_top() {
        let area = Rect::new(0, 0, 10, 5);
        assert_eq!(centered(area, 3, 2), Some(Rect::new(3, 1, 3, 2)));
    }

    #[test]
    fn centered_rejects_oversized_or_empty() {
        let area = Rect::new(0, 0, 4, 4);
        assert_eq!(centered(area, 5, 1), None);
        assert_eq!(centered(area, 1, 5), None);
        assert_eq!(centered(Rect::new(0, 0, 0, 4), 1, 1), None);
        assert_eq!(centered(area, 0, 0), None);
    }

    #[test]
    fn draws_the_grid_centered_with_the_callback_styling() {
        let table = parse_char_table("ab\ncd").unwrap();
        let mut terminal = Terminal::new(TestBackend::new(5, 3)).unwrap();
        terminal
            .draw(|frame| {
                draw_char_table(frame, frame.area(), &table, |idx, ch| {
                    let style = if idx == (TableIdx { x: 0, y: 0 }) {
                        Style::default().add_modifier(Modifier::BOLD)
                    } else {
                        Style::default()
                    };
                    (ch.to_ascii_uppercase(), style)
                });
            })
            .unwrap();

        let buffer = terminal.backend().buffer();
        let text: Vec<String> = (0..3)
            .map(|y| {
                (0..5)
                    .map(|x| buffer[(x, y)].symbol().to_string())
                    .collect::<String>()
            })
            .collect();
        assert_eq!(text, [" AB  ", " CD  ", "     "]);
    }

    #[test]
    fn clips_an_oversized_grid_to_its_top_left_corner() {
        let table = parse_char_table("abc\ndef\nghi").unwrap();
        let mut terminal = Terminal::new(TestBackend::new(2, 2)).unwrap();
        terminal
            .draw(|frame| {
                draw_char_table(frame, frame.area(), &table, |_, ch| (ch, Style::default()));
            })
            .unwrap();

        let buffer = terminal.backend().buffer();
        let text: Vec<String> = (0..2)
            .map(|y| {
                (0..2)
                    .map(|x| buffer[(x, y)].symbol().to_string())
                    .collect::<String>()
            })
            .collect();
        assert_eq!(text, ["ab", "de"]);
    }
}
