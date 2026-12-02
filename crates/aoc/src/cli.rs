//! The command-line surface: the clap definitions and the subcommand dispatcher.

use std::path::PathBuf;

use clap::{CommandFactory, Parser, Subcommand, ValueEnum};

use miette::Result;

use crate::commands;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
pub(crate) struct Cli {
    #[command(subcommand)]
    pub(crate) command: Command,
}

#[derive(Subcommand, Debug)]
pub(crate) enum Command {
    /// Solve a day and print its answer(s).
    Run(RunArgs),
    /// Download a day's puzzle input into the cache.
    Fetch(FetchArgs),
    /// Fetch a day's problem description into the cache as Markdown.
    ///
    /// Part One needs no session; with one, Part Two is included once you have
    /// answered Part One.
    Problem(ProblemArgs),
    /// Submit an answer to adventofcode.com.
    Submit(SubmitArgs),
    /// Open a day's puzzle input in the pager.
    ViewInput(ViewInputArgs),
    /// Print a shell completion script to stdout.
    ///
    /// Hidden from `--help`: it exists so the devshell can source completions.
    #[command(hide = true)]
    Completions(CompletionsArgs),
}

#[derive(clap::Args, Debug)]
pub(crate) struct CompletionsArgs {
    /// Shell to generate a completion script for.
    #[arg(value_enum)]
    pub(crate) shell: clap_complete::Shell,
}

#[derive(clap::Args, Debug)]
pub(crate) struct RunArgs {
    /// Day of the month (1-25); defaults to the newest registered solution.
    pub(crate) day: Option<u8>,

    /// Year to run; defaults to the newest year with a registered solution.
    #[arg(long)]
    pub(crate) year: Option<u16>,

    /// Only run one part; defaults to both.
    #[arg(long, value_enum)]
    pub(crate) part: Option<Part>,

    /// Submit the answer(s) instead of only printing them.
    ///
    /// Without `--part` both parts are submitted in order, part b gated on part
    /// a being solved. Parts already recorded in the local submissions store
    /// for this input are never resubmitted; use `aoc submit --answer` to force
    /// one through.
    #[arg(long, conflicts_with = "tui")]
    pub(crate) submit: bool,

    /// Render the day as an interactive TUI instead of printing answers.
    ///
    /// Not every day has a visualizer; the available (year, day) pairs are
    /// listed in the error message when one is missing.
    #[arg(long)]
    pub(crate) tui: bool,

    /// Input file, or a directory containing `dayNN.txt`.
    ///
    /// Defaults to the input cache, downloading the puzzle input on a miss.
    #[arg(short, long)]
    pub(crate) input: Option<PathBuf>,
}

#[derive(clap::Args, Debug)]
pub(crate) struct FetchArgs {
    /// Day of the month (1-25); defaults to the newest released puzzle.
    pub(crate) day: Option<u8>,

    /// Year to fetch; defaults to the newest released year.
    #[arg(long)]
    pub(crate) year: Option<u16>,
}

#[derive(clap::Args, Debug)]
pub(crate) struct ProblemArgs {
    /// Day of the month (1-25); defaults to the newest released puzzle.
    pub(crate) day: Option<u8>,

    /// Year to fetch the description for; defaults to the newest released year.
    #[arg(long)]
    pub(crate) year: Option<u16>,
}

#[derive(clap::Args, Debug)]
pub(crate) struct SubmitArgs {
    /// Day of the month (1-25); defaults to the newest released puzzle.
    pub(crate) day: Option<u8>,

    /// Year to submit for; defaults to the newest released year.
    #[arg(long)]
    pub(crate) year: Option<u16>,

    /// Part to submit.
    #[arg(long, value_enum)]
    pub(crate) part: Part,

    /// The answer to submit.
    #[arg(long)]
    pub(crate) answer: String,
}

#[derive(clap::Args, Debug)]
pub(crate) struct ViewInputArgs {
    /// Day of the month (1-25); defaults to the newest released puzzle.
    pub(crate) day: Option<u8>,

    /// Year to view; defaults to the newest released year.
    #[arg(long)]
    pub(crate) year: Option<u16>,
}

#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Part {
    A,
    B,
}

impl Part {
    /// `AoC`'s own numbering: part one is level 1, part two is level 2.
    pub(crate) fn level(self) -> u8 {
        match self {
            Part::A => 1,
            Part::B => 2,
        }
    }

    /// The letter used on the command line and in the submissions store.
    pub(crate) fn letter(self) -> char {
        match self {
            Part::A => 'a',
            Part::B => 'b',
        }
    }
}

/// Runs the parsed command line.
pub(crate) fn run(cli: &Cli) -> Result<()> {
    match &cli.command {
        Command::Run(args) => commands::run::run(args),
        Command::Fetch(args) => commands::fetch::fetch(args),
        Command::Problem(args) => commands::problem::problem(args),
        Command::Submit(args) => commands::submit::submit(args),
        Command::ViewInput(args) => commands::view_input::view_input(args),
        Command::Completions(args) => {
            completions(args);
            Ok(())
        }
    }
}

/// Writes a completion script for `shell` to stdout.
///
/// Writing to stdout is infallible as far as clap's generator is concerned — it
/// returns nothing to report — so the only caller folds this into an `Ok(())`.
fn completions(args: &CompletionsArgs) {
    let mut command = Cli::command();
    clap_complete::generate(args.shell, &mut command, "aoc", &mut std::io::stdout());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parts_map_to_levels() {
        assert_eq!(Part::A.level(), 1);
        assert_eq!(Part::B.level(), 2);
    }
}
