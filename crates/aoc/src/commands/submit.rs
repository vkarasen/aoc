//! `aoc submit` and the `aoc run --submit` machinery: send answers, report them.

use aoc_solutions::prelude::Answer;
use aoc_solutions::registry::DayEntry;

use aoc_web::{Client, Submissions, SubmitOutcome};

use miette::{IntoDiagnostic, Result};

use crate::cli::{Part, SubmitArgs};
use crate::resolve::{resolve_released_target, today};
use crate::session::{session, web_error};

pub(crate) fn submit(args: &SubmitArgs) -> Result<()> {
    let (year, day) = resolve_released_target(args.year, args.day, today());
    let client = Client::new(session()?.clone());

    // Fail fast on a dead cookie: submitting is the one path where the remote
    // side is the whole point, and AoC's answer page would otherwise report a
    // rejected session as an unrecognised response.
    client
        .check_session()
        .map_err(|err| web_error(err, year, day))?;

    let outcome = client
        .submit(year, day, args.part.level(), &args.answer)
        .map_err(|err| web_error(err, year, day))?;

    exit_with(report_submit_outcome(&outcome))
}

/// `aoc run --submit`: compute the answers and submit them in order.
///
/// With no `--part` both parts are attempted, part b only after part a reached a
/// solved state (`Correct` or `AlreadySolved`); a failure stops the run
/// non-zero without touching part b. The local submissions store is the guard:
/// a part it already records as solved for this input is reported and skipped,
/// so a correct answer is never sent twice.
pub(crate) fn submit_parts(
    entry: &DayEntry,
    year: u16,
    day: u8,
    parts: &[Part],
    input: &str,
    fingerprint: &str,
    submissions: &mut Submissions,
) -> Result<()> {
    // Resolved before anything is computed so a missing session fails cleanly.
    let client = Client::new(session()?.clone());

    for &part in parts {
        let letter = part.letter();
        if submissions.is_solved(fingerprint, year, day, letter) {
            println!("✓ already solved: part {letter} of {year} day {day}");
            continue;
        }

        let answer = part_answer(entry, year, day, part, input)?;
        let outcome = client
            .submit(year, day, part.level(), &answer.to_string())
            .map_err(|err| web_error(err, year, day))?;

        match outcome {
            SubmitOutcome::Correct => {
                submissions
                    .mark_solved(fingerprint, year, day, letter, answer)
                    .into_diagnostic()?;
                println!("✓ correct!");
            }
            SubmitOutcome::AlreadySolved => {
                // Record what we computed: the part counts as solved regardless.
                submissions
                    .mark_solved(fingerprint, year, day, letter, answer)
                    .into_diagnostic()?;
                println!("✓ already solved");
            }
            rejected => {
                // Stop here: part b must not be attempted after a failure.
                return exit_with(report_submit_outcome(&rejected));
            }
        }
    }

    Ok(())
}

/// The answer for one part, computed exactly the way `run` prints it.
pub(crate) fn part_answer(
    entry: &DayEntry,
    year: u16,
    day: u8,
    part: Part,
    input: &str,
) -> Result<Answer> {
    match part {
        Part::A => Ok((entry.part_a)(input).into_diagnostic()?),
        Part::B => match (entry.part_b)(input) {
            Some(answer) => Ok(answer.into_diagnostic()?),
            None => Err(miette::Report::msg(format!(
                "part b is not implemented yet for {year} day {day}"
            ))),
        },
    }
}

/// Turns an exit code into the process result: `0` is success, anything else
/// exits with that code.
pub(crate) fn exit_with(code: i32) -> Result<()> {
    if code == 0 {
        Ok(())
    } else {
        std::process::exit(code)
    }
}

/// Prints a submission outcome and returns the exit code it deserves.
///
/// Everything that is not accepted exits non-zero, so scripts can tell a wrong
/// answer from a right one.
fn report_submit_outcome(outcome: &SubmitOutcome) -> i32 {
    let (accepted, message) = describe_submit(outcome);
    if accepted {
        println!("{message}");
        0
    } else {
        eprintln!("{message}");
        1
    }
}

/// Maps a submission outcome to whether it was accepted and what to print.
///
/// The glyphs are shared with `run`: `✓` accepted, `✗` rejected, `⏳` retry
/// later (a rate limit or a too-fast resubmission is not the answer's fault).
fn describe_submit(outcome: &SubmitOutcome) -> (bool, String) {
    match outcome {
        SubmitOutcome::Correct => (true, "✓ correct!".to_owned()),
        SubmitOutcome::Incorrect {
            too_high: Some(true),
        } => (false, "✗ answer too high".to_owned()),
        SubmitOutcome::Incorrect {
            too_high: Some(false),
        } => (false, "✗ answer too low".to_owned()),
        SubmitOutcome::Incorrect { too_high: None } => (false, "✗ not the right answer".to_owned()),
        SubmitOutcome::Wait { seconds } => (
            false,
            format!("⏳ too soon — wait {seconds}s before submitting again"),
        ),
        SubmitOutcome::AlreadySolved => (true, "✓ already solved".to_owned()),
        SubmitOutcome::WrongLevel => (
            false,
            "✗ wrong level — submit against the right part".to_owned(),
        ),
        SubmitOutcome::RateLimited => (false, "✗ rate limited — wait before retrying".to_owned()),
        SubmitOutcome::Unknown(body) => (false, format!("✗ unrecognized response: {body}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case(SubmitOutcome::Correct, true, "✓ correct!")]
    #[case(
        SubmitOutcome::Incorrect { too_high: Some(true) },
        false,
        "✗ answer too high"
    )]
    #[case(
        SubmitOutcome::Incorrect { too_high: Some(false) },
        false,
        "✗ answer too low"
    )]
    #[case(
        SubmitOutcome::Incorrect { too_high: None },
        false,
        "✗ not the right answer"
    )]
    #[case(
        SubmitOutcome::Wait { seconds: 42 },
        false,
        "⏳ too soon — wait 42s before submitting again"
    )]
    #[case(SubmitOutcome::AlreadySolved, true, "✓ already solved")]
    #[case(
        SubmitOutcome::WrongLevel,
        false,
        "✗ wrong level — submit against the right part"
    )]
    #[case(
        SubmitOutcome::RateLimited,
        false,
        "✗ rate limited — wait before retrying"
    )]
    #[case(
        SubmitOutcome::Unknown("<html>".to_owned()),
        false,
        "✗ unrecognized response: <html>"
    )]
    fn submit_outcomes_map_to_messages(
        #[case] outcome: SubmitOutcome,
        #[case] accepted: bool,
        #[case] message: &str,
    ) {
        assert_eq!(describe_submit(&outcome), (accepted, message.to_owned()));
    }
}
