//! `aoc run`: compute a day's answers, print them, and optionally submit them.

use aoc_solutions::registry;

use aoc_web::{fingerprint, Submissions};

use miette::{IntoDiagnostic, Result};

use crate::cli::{Part, RunArgs};
use crate::commands::submit::submit_parts;
use crate::input::{resolve_input, submit_input};
use crate::resolve::{lookup_day, resolve_run_target};
use crate::tui::run_tui_command;

pub(crate) fn run(args: &RunArgs) -> Result<()> {
    let (year, day) = resolve_run_target(args.year, args.day, &registry::DAYS).into_diagnostic()?;

    if args.tui {
        return run_tui_command(year, day, args.input.as_deref());
    }

    // The entry is looked up before the input is resolved so that a
    // not-yet-implemented day fails without touching the network.
    let entry = lookup_day(year, day)?;
    let input = if args.submit && args.input.is_none() {
        submit_input(year, day)?
    } else {
        resolve_input(args.input.as_deref(), year, day)?
    };

    // The store is keyed on the input, so its fingerprint is needed on every
    // path: to skip parts that are already solved, and to mark printed answers
    // as confirmed.
    let fingerprint = fingerprint(&input);
    let mut submissions = Submissions::load();

    if args.submit {
        // `--part` picks one part; without it both are attempted, in order.
        let parts: Vec<Part> = match args.part {
            Some(part) => vec![part],
            None => vec![Part::A, Part::B],
        };
        return submit_parts(
            entry,
            year,
            day,
            &parts,
            &input,
            &fingerprint,
            &mut submissions,
        );
    }

    match args.part {
        Some(Part::A) => {
            let answer = (entry.part_a)(&input).into_diagnostic()?;
            println!(
                "part a: {answer}{}",
                confirmed(&submissions, &fingerprint, year, day, Part::A)
            );
        }
        Some(Part::B) => {
            if let Some(answer) = (entry.part_b)(&input) {
                println!(
                    "part b: {}{}",
                    answer.into_diagnostic()?,
                    confirmed(&submissions, &fingerprint, year, day, Part::B)
                );
            } else {
                eprintln!("part b is not implemented yet for {year} day {day}");
                std::process::exit(1);
            }
        }
        None => {
            let answer = (entry.part_a)(&input).into_diagnostic()?;
            println!(
                "part a: {answer}{}",
                confirmed(&submissions, &fingerprint, year, day, Part::A)
            );
            match (entry.part_b)(&input) {
                Some(answer) => println!(
                    "part b: {}{}",
                    answer.into_diagnostic()?,
                    confirmed(&submissions, &fingerprint, year, day, Part::B)
                ),
                None => println!("part b: not implemented yet"),
            }
        }
    }

    Ok(())
}

/// ` ✓` when this input's answer for `part` is recorded as solved, else nothing.
fn confirmed(
    submissions: &Submissions,
    fingerprint: &str,
    year: u16,
    day: u8,
    part: Part,
) -> &'static str {
    if submissions.is_solved(fingerprint, year, day, part.letter()) {
        " ✓"
    } else {
        ""
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn confirmed_marks_only_the_solved_input() {
        let dir = std::env::temp_dir().join(format!("aoc-cli-confirmed-{}", std::process::id()));
        let path = dir.join("submissions");
        let mut subs = Submissions::default();
        subs.mark_solved_in(&path, "fp", 2024, 1, 'a', 11).unwrap();

        assert_eq!(confirmed(&subs, "fp", 2024, 1, Part::A), " ✓");
        assert_eq!(confirmed(&subs, "fp", 2024, 1, Part::B), "");
        assert_eq!(confirmed(&subs, "other", 2024, 1, Part::A), "");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
