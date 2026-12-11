//! Day 10's TUI: level select plus an arrow-key broadcast playground.
//!
//! A child of the day module, so it reuses the solver's model instead of
//! duplicating it: [`Region`] and its distance/path search, [`step_broadcast`]
//! and [`all_sheltered`] are the same functions part B runs, which is what keeps
//! the playground honest — the counter on screen is the very movement model the
//! answer is built from.

use aoc_core::table::{into_shape, TableDir, TableIdx};
use aoc_framework::prelude::*;

use ratatui::crossterm::event::{KeyCode, KeyEvent};
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use ratatui::Frame;

use crate::viz::draw_char_table;
use std::collections::HashSet;
use vek::Vec2;

use super::{
    all_sheltered, parse_day, step_broadcast, Day, Region, EXAMPLE_1, EXAMPLE_2, EXAMPLE_3,
};

/// One selectable scene: the name shown in the menu and the region played.
struct Level {
    name: String,
    region: Region,
}

/// Which screen the visualizer shows: the level list or the playfield.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    Select,
    Play,
}

/// Level select plus an arrow-key broadcast playground.
///
/// Every level starts from its parsed state, so the playground can never drift
/// away from the input: `r` rebuilds it from `region.robots`.
struct Viz {
    levels: Vec<Level>,
    cursor: usize,
    mode: Mode,
    robots: Vec<TableIdx>,
    /// Each robot's unique start→shelter walk, fixed for the level so the
    /// overlay cannot drift while the broadcast moves the robots.
    paths: Vec<Vec<TableIdx>>,
    /// `shelter_dists[i]` is the distance map from robot `i`'s shelter at the
    /// end of its path, so the live counter is one lookup per robot rather than
    /// a BFS per robot per frame.
    shelter_dists: Vec<ndarray::Array2<usize>>,
    score: usize,
    won: bool,
}

/// Builds the visualizer: the three example regions first, then every region of
/// the real input.
fn visualize(input: &str) -> Result<Box<dyn aoc_framework::viz::Visualize>, AocError> {
    let day = Day::parse(reader(input))?;
    let mut levels = Vec::with_capacity(3 + day.regions.len());
    for (i, text) in [EXAMPLE_1, EXAMPLE_2, EXAMPLE_3].into_iter().enumerate() {
        levels.push(Level {
            name: format!("Example {}", i + 1),
            region: first_region(text)?,
        });
    }
    levels.extend(
        day.regions
            .into_iter()
            .enumerate()
            .map(|(i, region)| Level {
                name: format!("Input {}", i + 1),
                region,
            }),
    );
    Ok(Box::new(Viz {
        levels,
        cursor: 0,
        mode: Mode::Select,
        robots: Vec::new(),
        paths: Vec::new(),
        shelter_dists: Vec::new(),
        score: 0,
        won: false,
    }))
}

/// The single region an example string parses to.
fn first_region(input: &str) -> Result<Region, AocError> {
    parse_day(input)
        .map_err(AocError::Parse)?
        .regions
        .into_iter()
        .next()
        .ok_or_else(|| AocError::Parse("example region contains no table".to_string()))
}

impl Viz {
    /// Draws the level menu.
    fn draw_select(&self, frame: &mut Frame<'_>, area: Rect) {
        let mut lines = vec![
            Line::from(Span::styled(
                "Day 10 — pick a map",
                Style::default().add_modifier(Modifier::BOLD),
            )),
            Line::from(""),
        ];
        lines.extend(self.levels.iter().enumerate().map(|(i, level)| {
            let (marker, style) = if i == self.cursor {
                ("→ ", Style::default().fg(Color::Black).bg(Color::Cyan))
            } else {
                ("  ", Style::default())
            };
            Line::from(Span::styled(format!("{marker}{}", level.name), style))
        }));
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            "up/down select · enter play · q quit",
            Style::default().fg(Color::DarkGray),
        )));
        frame.render_widget(Paragraph::new(lines), area);
    }

    /// Draws the playground: the grid with each robot's path and the robots
    /// overlaid, then the status, distance and hint lines below it.
    fn draw_play(&self, frame: &mut Frame<'_>, area: Rect) {
        // Below five rows the grid plus the status, distance and hint lines
        // would push into the driver's footer row, so draw nothing at all.
        if area.height < 5 {
            return;
        }
        let level = &self.levels[self.cursor];
        // The driver paints its own one-row footer over the bottom line, so the
        // status, distance and hint lines sit above it and all four stay
        // readable. The grid is clipped (see `draw_char_table`) rather than
        // dropped: the real input's regions are wider than most terminals.
        let grid_height = area.height.saturating_sub(4);
        let grid = Rect {
            height: grid_height,
            ..area
        };
        // The overlay is static for the level, so the membership set is rebuilt
        // per frame from the tiny per-robot path vectors rather than stored.
        let path_cells: HashSet<TableIdx> = self.paths.iter().flatten().copied().collect();
        draw_char_table(frame, grid, &level.region.table, |idx, ch| {
            if self.robots.contains(&idx) {
                let style = if level.region.shelters.contains(&idx) {
                    Style::default().fg(Color::Black).bg(Color::Green)
                } else {
                    Style::default()
                        .fg(Color::Yellow)
                        .add_modifier(Modifier::BOLD)
                };
                return ('@', style);
            }
            let base = if ch == '@' { '.' } else { ch };
            let style = match base {
                '#' => Style::default().fg(Color::DarkGray),
                'S' => Style::default().fg(Color::Green),
                // Faint trail: a dim blue that is clearly not the wall gray, the
                // shelter green or the robot yellow, and it never wins over any
                // of them.
                _ if path_cells.contains(&idx) => Style::default()
                    .fg(Color::Rgb(60, 60, 120))
                    .add_modifier(Modifier::DIM),
                _ => Style::default(),
            };
            let glyph = if base == '.' && path_cells.contains(&idx) {
                '·'
            } else {
                base
            };
            (glyph, style)
        });

        let mut status = format!("instructions: {}", self.score);
        if self.won {
            status.push_str(" · solved!");
        }
        let status_style = if self.won {
            Style::default()
                .fg(Color::Green)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default()
        };
        let remaining = area.height - grid_height;
        let status_height = remaining.min(1);
        let status_row = area.y + grid_height;
        frame.render_widget(
            Paragraph::new(Span::styled(status, status_style)),
            Rect {
                y: status_row,
                height: status_height,
                ..area
            },
        );
        frame.render_widget(
            Paragraph::new(Span::styled(
                self.shelter_distance_line(),
                Style::default().fg(Color::Cyan),
            )),
            Rect {
                y: status_row + status_height,
                height: remaining.saturating_sub(1).min(1),
                ..area
            },
        );
        frame.render_widget(
            Paragraph::new(Span::styled(
                "arrows move · r reset · b menu · q quit",
                Style::default().fg(Color::DarkGray),
            )),
            Rect {
                y: status_row + status_height + 1,
                height: remaining.saturating_sub(2).min(1),
                ..area
            },
        );
    }

    /// Restores the selected level to its parsed starting state and rebuilds the
    /// per-robot path overlay and shelter distance maps.
    fn start_level(&mut self) {
        let level = &self.levels[self.cursor];
        let robots = level.region.robots.clone();
        let paths = level.region.paths_to_shelters();
        // Distance is symmetric, so a map from each shelter is the same map the
        // counter reads at the robot's current tile.
        let shelter_dists = paths
            .iter()
            .map(|path| match path.last() {
                Some(&shelter) => level.region.distances(shelter),
                None => ndarray::Array2::from_elem(level.region.table.raw_dim(), usize::MAX),
            })
            .collect();
        self.robots = robots;
        self.paths = paths;
        self.shelter_dists = shelter_dists;
        self.score = 0;
        self.won = false;
    }

    /// Each robot's live distance to its shelter, as `dist: 8 5 12`.
    fn shelter_distance_line(&self) -> String {
        let parts: Vec<String> = self
            .robots
            .iter()
            .enumerate()
            .map(|(i, robot)| {
                let dist = self
                    .shelter_dists
                    .get(i)
                    .map_or(usize::MAX, |map| map[into_shape(*robot)]);
                if dist == usize::MAX {
                    "-".to_string()
                } else {
                    dist.to_string()
                }
            })
            .collect();
        format!("dist: {}", parts.join(" "))
    }

    /// Moves the menu cursor one entry, wrapping around.
    fn move_cursor(&mut self, down: bool) {
        let len = self.levels.len();
        if len == 0 {
            return;
        }
        self.cursor = if down {
            (self.cursor + 1) % len
        } else {
            (self.cursor + len - 1) % len
        };
    }

    /// Broadcasts one move and re-checks the win condition.
    fn broadcast(&mut self, dir: TableDir) {
        if self.won {
            return;
        }
        let level = &self.levels[self.cursor];
        step_broadcast(&mut self.robots, &level.region.table, dir);
        self.score += 1;
        self.won = all_sheltered(&self.robots, &level.region.shelters);
    }
}

impl aoc_framework::viz::Visualize for Viz {
    fn draw(&self, frame: &mut Frame<'_>) {
        let area = frame.area();
        match self.mode {
            Mode::Select => self.draw_select(frame, area),
            Mode::Play => self.draw_play(frame, area),
        }
    }

    /// Nothing to step: this visualizer is driven entirely by keys, so the
    /// driver's play/pause and step keys have no work to do. Reporting `true`
    /// keeps playback from latching into "finished".
    fn advance(&mut self) -> bool {
        true
    }

    fn on_key(&mut self, key: KeyEvent) -> bool {
        match self.mode {
            Mode::Select => match key.code {
                KeyCode::Up => self.move_cursor(false),
                KeyCode::Down => self.move_cursor(true),
                KeyCode::Enter => {
                    self.start_level();
                    self.mode = Mode::Play;
                }
                _ => {}
            },
            Mode::Play => match key.code {
                KeyCode::Up => self.broadcast(Vec2 { x: 0, y: -1 }),
                KeyCode::Down => self.broadcast(Vec2 { x: 0, y: 1 }),
                KeyCode::Left => self.broadcast(Vec2 { x: -1, y: 0 }),
                KeyCode::Right => self.broadcast(Vec2 { x: 1, y: 0 }),
                KeyCode::Char('r') => self.start_level(),
                KeyCode::Char('b') => self.mode = Mode::Select,
                _ => {}
            },
        }
        false
    }
}

aoc_framework::register_visualize!(2026, 10, visualize);
