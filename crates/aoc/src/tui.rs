//! The `--tui` terminal driver: raw mode, the event loop, and the footer.

use std::path::Path;
use std::time::Duration;

use aoc_solutions::viz::Visualize;

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use miette::{IntoDiagnostic, Result};
use ratatui::backend::CrosstermBackend;
use ratatui::widgets::Paragraph;
use ratatui::{Frame, Terminal};

use crate::input::resolve_input;
use crate::resolve::lookup_visualizer;

pub(crate) fn run_tui_command(year: u16, day: u8, input: Option<&Path>) -> Result<()> {
    let entry = lookup_visualizer(year, day)?;
    let input = resolve_input(input, year, day)?;

    let mut viz = (entry.new)(&input).into_diagnostic()?;
    run_terminal(viz.as_mut())
}

/// How long to wait for a key before auto-advancing one step while playing.
const FRAME_TICK: Duration = Duration::from_millis(100);

fn run_terminal(viz: &mut dyn Visualize) -> Result<()> {
    enable_raw_mode().into_diagnostic()?;
    let mut stdout = std::io::stdout();
    if let Err(err) = crossterm::execute!(stdout, EnterAlternateScreen) {
        let _ = disable_raw_mode();
        return Err(miette::Report::from_err(err));
    }

    let backend = CrosstermBackend::new(std::io::stdout());
    let mut terminal = match Terminal::new(backend) {
        Ok(terminal) => terminal,
        Err(err) => {
            restore_terminal_hardware();
            return Err(miette::Report::from_err(err));
        }
    };

    // Restore unconditionally: a panic in the loop would otherwise leave the
    // user with a raw terminal and an alternate screen.
    let outcome = tui_loop(&mut terminal, viz);
    let restored = restore_terminal(&mut terminal);
    outcome?;
    restored.into_diagnostic()?;
    Ok(())
}

fn restore_terminal_hardware() {
    let _ = disable_raw_mode();
    let _ = crossterm::execute!(std::io::stdout(), LeaveAlternateScreen);
}

fn restore_terminal(
    terminal: &mut Terminal<CrosstermBackend<std::io::Stdout>>,
) -> std::io::Result<()> {
    disable_raw_mode()?;
    crossterm::execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()
}

fn tui_loop(
    terminal: &mut Terminal<CrosstermBackend<std::io::Stdout>>,
    viz: &mut dyn Visualize,
) -> Result<()> {
    let mut playing = false;
    let mut finished = false;

    loop {
        terminal
            .draw(|frame| draw_frame(frame, viz, playing, finished))
            .into_diagnostic()?;

        // Without a key press, a tick either advances playback or just idles.
        if !event::poll(FRAME_TICK).into_diagnostic()? {
            if playing && !step(viz, &mut finished) {
                playing = false;
            }
            continue;
        }

        let Event::Key(key) = event::read().into_diagnostic()? else {
            continue;
        };
        if key.kind != KeyEventKind::Press {
            // Key repeats/releases (Windows, kitty protocol) are not user actions.
            continue;
        }
        if handle_key(key, &mut playing, &mut finished, viz) {
            return Ok(());
        }
    }
}

/// Returns `true` when the loop should quit.
fn handle_key(
    key: KeyEvent,
    playing: &mut bool,
    finished: &mut bool,
    viz: &mut dyn Visualize,
) -> bool {
    match key.code {
        KeyCode::Char('q') | KeyCode::Esc => true,
        KeyCode::Char(' ') => {
            *playing = !*playing;
            false
        }
        KeyCode::Right | KeyCode::Char('n') | KeyCode::Enter => {
            if !step(viz, finished) {
                *playing = false;
            }
            false
        }
        _ => false,
    }
}

/// Advance the visualizer one step and report whether there was one.
fn step(viz: &mut dyn Visualize, finished: &mut bool) -> bool {
    let advanced = viz.advance();
    *finished = !advanced;
    advanced
}

fn draw_frame(frame: &mut Frame<'_>, viz: &dyn Visualize, playing: bool, finished: bool) {
    viz.draw(frame);

    let area = frame.area();
    if area.height == 0 {
        return;
    }

    let state = if finished {
        "done"
    } else if playing {
        "playing"
    } else {
        "paused"
    };
    let footer = Paragraph::new(format!("[{state}] space play/pause · → step · q quit"));
    let footer_area = ratatui::layout::Rect {
        x: area.x,
        y: area.y + area.height - 1,
        width: area.width,
        height: 1,
    };
    frame.render_widget(footer, footer_area);
}
