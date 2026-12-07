//! `aoc submit` and the `aoc run --submit` machinery: send answers, report them.

use aoc_framework::prelude::{Answer, AocError};
use aoc_framework::registry::DayEntry;

use aoc_web::{Client, Submissions, SubmitOutcome};

use miette::{IntoDiagnostic, Result};

use crate::answers::{compute, not_implemented_line, part_line, PartAnswer};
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

    exit_with(report_outcome(args.part, &args.answer, &outcome))
}

/// `aoc run --submit`: compute the answers and submit them in order.
///
/// With no `--part` both parts are attempted, part b only after part a reached a
/// solved state (`Correct` or `AlreadySolved`); a failure stops the run
/// non-zero without submitting part b. The local submissions store is the guard:
/// a part it already records as solved for this input is reported and skipped,
/// so a correct answer is never sent twice.
///
/// A part the day does not implement is **informational**: it is printed and
/// skipped, and the exit code stays whatever the submitted parts made it —
/// submitting part a of a day whose part b is still unwritten is the normal
/// state of a day in progress, not a failure.
///
/// The day is solved once up front ([`compute`]); only the submitting and
/// reporting are sequential.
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

    for (part, computed) in compute(entry, parts, input).into_diagnostic()? {
        let letter = part.letter();
        let answer = match part_step(computed) {
            PartStep::Answer(result) => result.into_diagnostic()?,
            PartStep::NotImplemented => {
                // Informational, not an error: `run` prints the same line, and a
                // day with only part a written must still submit cleanly.
                println!("{}", not_implemented_line(part));
                continue;
            }
        };

        if submissions.is_solved(fingerprint, year, day, letter) {
            println!("{}  ✓ already solved", part_line(part, &answer));
            continue;
        }

        let outcome = client
            .submit(year, day, part.level(), &answer.to_string())
            .map_err(|err| web_error(err, year, day))?;

        match outcome {
            SubmitOutcome::Correct | SubmitOutcome::AlreadySolved => {
                // Record what we computed: the part counts as solved regardless.
                submissions
                    .mark_solved(fingerprint, year, day, letter, &answer.to_string())
                    .into_diagnostic()?;
                println!("{}", outcome_line(part, &answer.to_string(), &outcome).1);
            }
            rejected => {
                // Stop here: part b must not be attempted after a failure.
                return exit_with(report_outcome(part, &answer.to_string(), &rejected));
            }
        }
    }

    Ok(())
}

/// What `--submit` does with one requested part, decided before any network I/O.
///
/// `NotImplemented` is a *step*, not an error: the part is skipped with a note
/// and the run continues, so a day whose part b is still unwritten submits its
/// part a and exits successfully.
#[derive(Debug)]
enum PartStep {
    /// Submit/report this answer.
    Answer(Result<Answer, AocError>),
    /// The day has no answer for this part yet — print a note, keep going.
    NotImplemented,
}

fn part_step(computed: PartAnswer) -> PartStep {
    match computed {
        PartAnswer::Computed(result) => PartStep::Answer(result),
        PartAnswer::NotImplemented => PartStep::NotImplemented,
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

/// Prints an outcome as `<part> <answer>  <status>` and returns its exit code.
///
/// Everything that is not accepted exits non-zero, so scripts can tell a wrong
/// answer from a right one.
fn report_outcome(part: Part, answer: &str, outcome: &SubmitOutcome) -> i32 {
    let (accepted, line) = outcome_line(part, answer, outcome);
    if accepted {
        println!("{line}");
        0
    } else {
        eprintln!("{line}");
        1
    }
}

/// The single line reporting `outcome` for `part`, and whether it was accepted.
///
/// The answer is always part of the line: it is what was submitted, and the
/// status alone would leave the reader guessing which answer it refers to.
fn outcome_line(part: Part, answer: &str, outcome: &SubmitOutcome) -> (bool, String) {
    let (accepted, status) = describe_submit(outcome);
    (accepted, format!("{}  {status}", part_line(part, answer)))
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

    #[test]
    fn an_unimplemented_part_is_a_skip_not_an_error() {
        // Part a still submits; part b is skipped with an informational note, so
        // the exit code comes from part a alone.
        assert!(matches!(
            part_step(PartAnswer::NotImplemented),
            PartStep::NotImplemented
        ));
        assert!(matches!(
            part_step(PartAnswer::Computed(Ok(Answer::from(7)))),
            PartStep::Answer(Ok(answer)) if answer == "7"
        ));
    }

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

    #[rstest]
    #[case(
        Part::A,
        "12345",
        SubmitOutcome::Correct,
        true,
        "part a: 12345  ✓ correct!"
    )]
    #[case(
        Part::B,
        "67890",
        SubmitOutcome::AlreadySolved,
        true,
        "part b: 67890  ✓ already solved"
    )]
    #[case(
        Part::A,
        "1",
        SubmitOutcome::Incorrect { too_high: Some(true) },
        false,
        "part a: 1  ✗ answer too high"
    )]
    #[case(
        Part::B,
        "2",
        SubmitOutcome::Wait { seconds: 3 },
        false,
        "part b: 2  ⏳ too soon — wait 3s before submitting again"
    )]
    fn outcome_lines_lead_with_the_labelled_answer(
        #[case] part: Part,
        #[case] answer: &str,
        #[case] outcome: SubmitOutcome,
        #[case] accepted: bool,
        #[case] line: &str,
    ) {
        assert_eq!(
            outcome_line(part, answer, &outcome),
            (accepted, line.to_owned())
        );
    }
}
