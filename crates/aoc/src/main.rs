//! The `aoc` CLI: run solutions, fetch (and cache) inputs, submit answers.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Duration;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand, ValueEnum};

use aoc::error::AocError;
use aoc::registry::{self, DayEntry};
use aoc::viz::Visualize;

use aoc_web::{cache, Client, Session, SubmitOutcome, WebError};

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use ratatui::backend::CrosstermBackend;
use ratatui::widgets::Paragraph;
use ratatui::{Frame, Terminal};

/// What the user should do when there is no session cookie.
const MISSING_SESSION_HELP: &str =
    "no session cookie — set AOC_SESSION or write it to ~/.config/aoc/session \
     (export it from your browser's adventofcode.com cookies)";

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand, Debug)]
enum Command {
    /// Solve a day and print its answer(s).
    Run(RunArgs),
    /// Download a day's puzzle input into the cache.
    Fetch(FetchArgs),
    /// Submit an answer to adventofcode.com.
    Submit(SubmitArgs),
    /// Open a day's puzzle input in the pager.
    ViewInput(ViewInputArgs),
}

#[derive(clap::Args, Debug)]
struct RunArgs {
    /// Day of the month (1-25); defaults to the newest registered solution.
    day: Option<u8>,

    /// Year to run; defaults to the newest year with a registered solution.
    #[arg(long)]
    year: Option<u16>,

    /// Only run one part; defaults to both.
    #[arg(long, value_enum)]
    part: Option<Part>,

    /// Render the day as an interactive TUI instead of printing answers.
    ///
    /// Not every day has a visualizer; the available (year, day) pairs are
    /// listed in the error message when one is missing.
    #[arg(long)]
    tui: bool,

    /// Input file, or a directory containing `dayNN.txt`.
    ///
    /// Defaults to the input cache, downloading the puzzle input on a miss.
    #[arg(short, long)]
    input: Option<PathBuf>,
}

#[derive(clap::Args, Debug)]
struct FetchArgs {
    /// Day of the month (1-25); defaults to the newest released puzzle.
    day: Option<u8>,

    /// Year to fetch; defaults to the newest released year.
    #[arg(long)]
    year: Option<u16>,
}

#[derive(clap::Args, Debug)]
struct SubmitArgs {
    /// Day of the month (1-25); defaults to the newest released puzzle.
    day: Option<u8>,

    /// Year to submit for; defaults to the newest released year.
    #[arg(long)]
    year: Option<u16>,

    /// Part to submit.
    #[arg(long, value_enum)]
    part: Part,

    /// The answer to submit.
    #[arg(long)]
    answer: String,
}

#[derive(clap::Args, Debug)]
struct ViewInputArgs {
    /// Day of the month (1-25); defaults to the newest released puzzle.
    day: Option<u8>,

    /// Year to view; defaults to the newest released year.
    #[arg(long)]
    year: Option<u16>,
}

#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
enum Part {
    A,
    B,
}

impl Part {
    /// AoC's own numbering: part one is level 1, part two is level 2.
    fn level(self) -> u8 {
        match self {
            Part::A => 1,
            Part::B => 2,
        }
    }
}

/// A cached session load; the error is flattened to a message because
/// [`WebError`] is not `Clone` and the result is shared for the whole process.
type SessionLoad = std::result::Result<Session, String>;

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Command::Run(args) => run(args),
        Command::Fetch(args) => fetch(args),
        Command::Submit(args) => submit(args),
        Command::ViewInput(args) => view_input(args),
    }
}

fn run(args: RunArgs) -> Result<()> {
    let (year, day) = resolve_run_target(args.year, args.day, &registry::DAYS)?;

    if args.tui {
        return run_tui_command(year, day, args.input.as_deref());
    }

    // The entry is looked up before the input is resolved so that a
    // not-yet-implemented day fails without touching the network.
    let entry = lookup_day(year, day)?;
    let input = resolve_input(args.input.as_deref(), year, day)?;

    match args.part {
        Some(Part::A) => println!("part a: {}", (entry.part_a)(&input)?),
        Some(Part::B) => match (entry.part_b)(&input) {
            Some(answer) => println!("part b: {}", answer?),
            None => {
                eprintln!("part b is not implemented yet for {year} day {day}");
                std::process::exit(1);
            }
        },
        None => {
            println!("part a: {}", (entry.part_a)(&input)?);
            match (entry.part_b)(&input) {
                Some(answer) => println!("part b: {}", answer?),
                None => println!("part b: not implemented yet"),
            }
        }
    }

    Ok(())
}

fn fetch(args: FetchArgs) -> Result<()> {
    let (year, day) = resolve_released_target(args.year, args.day, today());
    let client = Client::new(session()?.clone());

    // `ensure_input` only reports the path, so ask the cache first to tell the
    // user whether this was a download or a hit.
    let cached = cache::input_path(year, day).is_file();
    let path = client
        .ensure_input(year, day)
        .map_err(|err| web_error(err, year, day))
        .with_context(|| format!("could not fetch the input for {year} day {day}"))?;

    if cached {
        println!("{} (already cached)", path.display());
    } else {
        println!("{} (downloaded {year} day {day})", path.display());
    }
    Ok(())
}

fn view_input(args: ViewInputArgs) -> Result<()> {
    let (year, day) = resolve_released_target(args.year, args.day, today());
    let client = Client::new(session()?.clone());
    let path = client
        .ensure_input(year, day)
        .map_err(|err| web_error(err, year, day))
        .with_context(|| format!("could not fetch the input for {year} day {day}"))?;

    let pager = pager();
    let status = std::process::Command::new(&pager)
        .arg(&path)
        .status()
        .with_context(|| format!("failed to start the pager '{pager}'"))?;

    if !status.success() {
        anyhow::bail!("the pager '{pager}' exited with {status}");
    }
    Ok(())
}

/// The pager to open inputs with: `$PAGER` when set and non-empty, else `less`.
fn pager() -> String {
    match std::env::var("PAGER") {
        Ok(pager) if !pager.trim().is_empty() => pager,
        _ => "less".to_owned(),
    }
}

fn submit(args: SubmitArgs) -> Result<()> {
    let (year, day) = resolve_released_target(args.year, args.day, today());
    let client = Client::new(session()?.clone());
    let outcome = client
        .submit(year, day, args.part.level(), &args.answer)
        .map_err(|err| web_error(err, year, day))?;

    let (accepted, message) = describe_submit(&outcome);
    if accepted {
        println!("{message}");
        Ok(())
    } else {
        eprintln!("{message}");
        std::process::exit(1)
    }
}

/// Maps a submission outcome to whether it was accepted and what to print.
///
/// Everything that is not accepted exits non-zero, so scripts can tell a wrong
/// answer from a right one.
fn describe_submit(outcome: &SubmitOutcome) -> (bool, String) {
    match outcome {
        SubmitOutcome::Correct => (true, "✓ correct!".to_owned()),
        SubmitOutcome::Incorrect {
            too_high: Some(true),
        } => (false, "answer too high".to_owned()),
        SubmitOutcome::Incorrect {
            too_high: Some(false),
        } => (false, "answer too low".to_owned()),
        SubmitOutcome::Incorrect { too_high: None } => (false, "not the right answer".to_owned()),
        SubmitOutcome::Wait { seconds } => (
            false,
            format!("too soon — wait {seconds}s before submitting again"),
        ),
        SubmitOutcome::AlreadySolved => (true, "already solved".to_owned()),
        SubmitOutcome::WrongLevel => (
            false,
            "wrong level — submit against the right part".to_owned(),
        ),
        SubmitOutcome::RateLimited => (false, "rate limited — wait before retrying".to_owned()),
        SubmitOutcome::Unknown(body) => (false, format!("unrecognized response: {body}")),
    }
}

/// The (year, day) `run`/`--tui` should use: the given values, or the newest
/// registered solution for whatever was left out.
fn resolve_run_target(
    year: Option<u16>,
    day: Option<u8>,
    days: &[DayEntry],
) -> std::result::Result<(u16, u8), AocError> {
    let year = match year {
        Some(year) => year,
        None => days
            .iter()
            .map(|entry| entry.year)
            .max()
            .ok_or_else(|| no_solutions("no solutions are registered in this build"))?,
    };

    let Some(day) = day else {
        return days
            .iter()
            .filter(|entry| entry.year == year)
            .map(|entry| entry.day)
            .max()
            .map(|day| (year, day))
            .ok_or_else(|| no_solutions(format!("no solution is registered for year {year}")));
    };

    Ok((year, day))
}

/// The (year, day) `fetch`/`submit` should use: the given values, or the newest
/// puzzle that is already released according to Advent of Code's calendar.
fn resolve_released_target(year: Option<u16>, day: Option<u8>, today: (i32, u8, u8)) -> (u16, u8) {
    let (today_year, today_month, today_day) = today;
    let (latest_year, latest_day) = aoc_web::latest_released((
        today_year as u32,
        u32::from(today_month),
        u32::from(today_day),
    ));
    (year.unwrap_or(latest_year), day.unwrap_or(latest_day))
}

/// Today, as the user's calendar sees it: `(year, month, day)` from local time,
/// falling back to UTC when the local offset cannot be determined.
///
/// AoC unlocks puzzles at 05:00 UTC (midnight EST), so a UTC date lags the local
/// date for everyone east of UTC; the default should follow the user's day.
fn today() -> (i32, u8, u8) {
    let now = time::OffsetDateTime::now_local().unwrap_or_else(|_| time::OffsetDateTime::now_utc());
    (now.year(), u8::from(now.month()), now.day())
}

fn no_solutions(message: impl Into<String>) -> AocError {
    let message: String = message.into();
    AocError::Other(message.into())
}

/// The session, loaded from `AOC_SESSION` / the config file at most once.
fn session() -> Result<&'static Session> {
    static SESSION: OnceLock<SessionLoad> = OnceLock::new();

    match SESSION.get_or_init(|| {
        Session::load_required().map_err(|err| match err {
            WebError::MissingSession => MISSING_SESSION_HELP.to_owned(),
            other => other.to_string(),
        })
    }) {
        Ok(session) => Ok(session),
        Err(message) => Err(anyhow::anyhow!("{message}")),
    }
}

/// Turns a [`WebError`] into a message that says what the user can do about it.
fn web_error(err: WebError, year: u16, day: u8) -> anyhow::Error {
    match err {
        WebError::MissingSession => anyhow::anyhow!(MISSING_SESSION_HELP),
        WebError::NotReleased => {
            anyhow::anyhow!("day {year}/{day} is not released yet (or your session is invalid)")
        }
        WebError::Http { status, url } => anyhow::anyhow!("HTTP {status} for {url}"),
        other => other.into(),
    }
}

/// The puzzle input for `year`/`day`: the `-i` file/directory when given, and
/// the input cache (fetching on a miss) otherwise.
fn resolve_input(input: Option<&Path>, year: u16, day: u8) -> Result<String> {
    let path = match input {
        Some(path) => input_file_path(path, day),
        None => {
            let client = Client::new(session()?.clone());
            client
                .ensure_input(year, day)
                .map_err(|err| web_error(err, year, day))
                .with_context(|| format!("could not load the input for {year} day {day}"))?
        }
    };

    std::fs::read_to_string(&path)
        .with_context(|| format!("failed to read input file {}", path.display()))
}

/// A directory means "the conventional layout": `<dir>/dayNN.txt`.
fn input_file_path(path: &Path, day: u8) -> PathBuf {
    if path.is_dir() {
        path.join(format!("day{day:02}")).with_extension("txt")
    } else {
        path.to_path_buf()
    }
}

fn lookup_day(year: u16, day: u8) -> Result<&'static DayEntry> {
    if let Some(entry) = registry::DAYS
        .iter()
        .find(|entry| entry.year == year && entry.day == day)
    {
        return Ok(entry);
    }

    let available = describe_available(
        registry::DAYS
            .iter()
            .filter(|entry| entry.year == year)
            .map(|entry| (entry.year, entry.day))
            .collect(),
    );
    anyhow::bail!(
        "no solution registered for year {year}, day {day}. Available (year, day): {available}"
    )
}

fn lookup_visualizer(year: u16, day: u8) -> Result<&'static registry::VisualizerEntry> {
    if let Some(entry) = registry::VISUALIZERS
        .iter()
        .find(|entry| entry.year == year && entry.day == day)
    {
        return Ok(entry);
    }

    let available = describe_available(
        registry::VISUALIZERS
            .iter()
            .filter(|entry| entry.year == year)
            .map(|entry| (entry.year, entry.day))
            .collect(),
    );
    anyhow::bail!(
        "no visualizer registered for year {year}, day {day}. Available (year, day): {available}"
    )
}

fn describe_available(mut pairs: Vec<(u16, u8)>) -> String {
    pairs.sort_unstable();
    pairs.dedup();
    if pairs.is_empty() {
        return "none".to_owned();
    }
    pairs
        .iter()
        .map(|(year, day)| format!("({year}, {day})"))
        .collect::<Vec<_>>()
        .join(", ")
}

fn run_tui_command(year: u16, day: u8, input: Option<&Path>) -> Result<()> {
    let entry = lookup_visualizer(year, day)?;
    let input = resolve_input(input, year, day)?;

    let mut viz = (entry.new)(&input)?;
    run_terminal(viz.as_mut())
}

/// How long to wait for a key before auto-advancing one step while playing.
const FRAME_TICK: Duration = Duration::from_millis(100);

fn run_terminal(viz: &mut dyn Visualize) -> Result<()> {
    enable_raw_mode()?;
    let mut stdout = std::io::stdout();
    if let Err(err) = crossterm::execute!(stdout, EnterAlternateScreen) {
        let _ = disable_raw_mode();
        return Err(err.into());
    }

    let backend = CrosstermBackend::new(std::io::stdout());
    let mut terminal = match Terminal::new(backend) {
        Ok(terminal) => terminal,
        Err(err) => {
            restore_terminal_hardware();
            return Err(err.into());
        }
    };

    // Restore unconditionally: a panic in the loop would otherwise leave the
    // user with a raw terminal and an alternate screen.
    let outcome = tui_loop(&mut terminal, viz);
    let restored = restore_terminal(&mut terminal);
    outcome?;
    restored?;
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
        terminal.draw(|frame| draw_frame(frame, viz, playing, finished))?;

        // Without a key press, a tick either advances playback or just idles.
        if !event::poll(FRAME_TICK)? {
            if playing && !step(viz, &mut finished) {
                playing = false;
            }
            continue;
        }

        let Event::Key(key) = event::read()? else {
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

#[cfg(test)]
mod tests {
    use super::*;
    use aoc::prelude::Answer;
    use rstest::rstest;

    fn part_a_stub(_: &str) -> std::result::Result<Answer, AocError> {
        Ok(0)
    }

    fn part_b_stub(_: &str) -> Option<std::result::Result<Answer, AocError>> {
        None
    }

    fn registry_of(entries: &[(u16, u8)]) -> Vec<DayEntry> {
        entries
            .iter()
            .map(|&(year, day)| DayEntry {
                year,
                day,
                part_a: part_a_stub,
                part_b: part_b_stub,
            })
            .collect()
    }

    fn run_target(pairs: &[(u16, u8)], year: Option<u16>, day: Option<u8>) -> (u16, u8) {
        resolve_run_target(year, day, &registry_of(pairs)).expect("target should resolve")
    }

    #[test]
    fn run_defaults_to_the_newest_year_and_its_newest_day() {
        let days = [(2023, 5), (2024, 1), (2024, 3)];
        assert_eq!(run_target(&days, None, None), (2024, 3));
    }

    #[test]
    fn run_honours_an_explicit_year_and_day() {
        let days = [(2023, 5), (2024, 1), (2024, 3)];
        assert_eq!(run_target(&days, Some(2023), Some(11)), (2023, 11));
    }

    #[test]
    fn run_picks_the_newest_day_of_an_explicit_year() {
        let days = [(2023, 5), (2024, 1), (2024, 3)];
        assert_eq!(run_target(&days, Some(2023), None), (2023, 5));
    }

    #[test]
    fn run_keeps_an_explicit_day_and_defaults_the_year() {
        let days = [(2023, 5), (2024, 1), (2024, 3)];
        assert_eq!(run_target(&days, None, Some(2)), (2024, 2));
    }

    #[test]
    fn run_fails_without_any_solutions() {
        let err = resolve_run_target(None, None, &[]).expect_err("empty registry must fail");
        assert!(
            err.to_string().contains("no solutions are registered"),
            "got {err}"
        );
    }

    #[test]
    fn run_fails_for_a_year_without_solutions() {
        let days = registry_of(&[(2024, 1)]);
        let err = resolve_run_target(Some(2020), None, &days).expect_err("2020 has no solutions");
        assert!(
            err.to_string().contains("no solution is registered"),
            "got {err}"
        );
    }

    #[rstest]
    #[case(None, None, (2024, 12, 5), (2024, 5))]
    #[case(Some(2023), None, (2024, 12, 5), (2023, 5))]
    #[case(None, Some(2), (2024, 12, 5), (2024, 2))]
    #[case(Some(2023), Some(7), (2024, 12, 5), (2023, 7))]
    #[case(None, None, (2024, 12, 1), (2024, 1))]
    #[case(None, None, (2024, 12, 25), (2024, 25))]
    #[case(None, None, (2024, 12, 26), (2024, 25))]
    #[case(None, None, (2024, 12, 31), (2024, 25))]
    #[case(None, None, (2025, 1, 1), (2024, 25))]
    #[case(None, None, (2025, 11, 30), (2024, 25))]
    fn released_targets_default_to_the_newest_released_puzzle(
        #[case] year: Option<u16>,
        #[case] day: Option<u8>,
        #[case] today: (i32, u8, u8),
        #[case] expected: (u16, u8),
    ) {
        assert_eq!(resolve_released_target(year, day, today), expected);
    }

    #[rstest]
    #[case(SubmitOutcome::Correct, true, "✓ correct!")]
    #[case(
        SubmitOutcome::Incorrect { too_high: Some(true) },
        false,
        "answer too high"
    )]
    #[case(
        SubmitOutcome::Incorrect { too_high: Some(false) },
        false,
        "answer too low"
    )]
    #[case(
        SubmitOutcome::Incorrect { too_high: None },
        false,
        "not the right answer"
    )]
    #[case(
        SubmitOutcome::Wait { seconds: 42 },
        false,
        "too soon — wait 42s before submitting again"
    )]
    #[case(SubmitOutcome::AlreadySolved, true, "already solved")]
    #[case(
        SubmitOutcome::WrongLevel,
        false,
        "wrong level — submit against the right part"
    )]
    #[case(
        SubmitOutcome::RateLimited,
        false,
        "rate limited — wait before retrying"
    )]
    #[case(
        SubmitOutcome::Unknown("<html>".to_owned()),
        false,
        "unrecognized response: <html>"
    )]
    fn submit_outcomes_map_to_messages(
        #[case] outcome: SubmitOutcome,
        #[case] accepted: bool,
        #[case] message: &str,
    ) {
        assert_eq!(describe_submit(&outcome), (accepted, message.to_owned()));
    }

    #[test]
    fn parts_map_to_levels() {
        assert_eq!(Part::A.level(), 1);
        assert_eq!(Part::B.level(), 2);
    }

    #[test]
    fn input_directory_paths_are_padded() {
        let dir = std::env::temp_dir().join(format!("aoc-cli-input-dir-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("create the temp dir");
        assert_eq!(
            input_file_path(&dir, 7),
            dir.join("day07.txt"),
            "a directory means <dir>/dayNN.txt"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn input_file_paths_are_used_as_given() {
        let file = Path::new("/tmp/puzzle.txt");
        assert_eq!(input_file_path(file, 7), PathBuf::from("/tmp/puzzle.txt"));
    }

    #[test]
    fn missing_input_files_produce_a_contextual_error() {
        let err = resolve_input(Some(Path::new("/nonexistent")), 2024, 1)
            .expect_err("/nonexistent does not exist");
        let rendered = format!("{err:#}");
        assert!(
            rendered.contains("failed to read input file /nonexistent"),
            "got {rendered}"
        );
    }
}
