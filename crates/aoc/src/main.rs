//! The `aoc` CLI: run solutions, fetch (and cache) inputs, submit answers.
//!
//! This file is only the entry point: [`cli`] owns the command line, the
//! `commands` modules own the subcommand flows, and the helpers they share live
//! in [`answers`], [`input`], [`resolve`], [`session`] and [`tui`]. Every failure is reported
//! as a [`miette`] diagnostic, so errors render the same way everywhere.

mod answers;
mod cli;
mod commands;
mod input;
mod resolve;
mod session;
mod tui;

use std::process::ExitCode;

// Link anchor, not dead code: `aoc` no longer names any `aoc_solutions` symbol,
// but the day crates' `#[distributed_slice]` entries only reach the binary if
// the crate is linked. Without this line `registry::DAYS` is empty at runtime
// (`no solution registered for …`) even though everything compiles.
use aoc_solutions as _;

use clap::Parser;

fn main() -> ExitCode {
    match cli::run(&cli::Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        // `{report:?}` is miette's fancy renderer: it prints the message with
        // its context chain instead of a bare `Debug` dump.
        Err(report) => {
            eprintln!("{report:?}");
            ExitCode::FAILURE
        }
    }
}
