//! Solving a day and laying its answers out per part.
//!
//! The registry stores one `solve` pointer per day: it parses the input once and
//! then computes both parts, in parallel, inside the library (`rayon::join`).
//! So there is nothing to scatter here — this module makes the single call and
//! maps the `(part a, part b)` pair onto whichever parts were requested.
//! Printing and submitting stay sequential, so part b is still only reported
//! (and only submitted) after part a.

use std::fmt::Display;
use std::io::Cursor;

use aoc_framework::prelude::{Answer, AocError};
use aoc_framework::registry::{DayEntry, Solved};

use crate::cli::Part;

/// What a requested part resolved to.
#[derive(Debug)]
pub(crate) enum PartAnswer {
    /// The day has no part b at all (its `part_b` returned `None`).
    NotImplemented,
    /// The solver produced this answer.
    Computed(Result<Answer, AocError>),
}

/// Solves `entry` once and returns the requested parts' answers in request
/// order.
///
/// The puzzle input is handed over as a buffered reader over the caller's
/// string, which is what the registry's `solve` consumes. A failure to parse or
/// to solve part a surfaces here, before anything is printed.
///
/// # Errors
///
/// Returns [`AocError`] when the input does not parse as the day's model or when
/// part a fails.
pub(crate) fn compute(
    entry: &DayEntry,
    parts: &[Part],
    input: &str,
) -> Result<Vec<(Part, PartAnswer)>, AocError> {
    let mut reader = Cursor::new(input.as_bytes());
    let (a, b): Solved = (entry.solve)(&mut reader)?;

    Ok(parts
        .iter()
        .map(|&part| (part, part_answer(part, a.clone(), b.clone())))
        .collect())
}

/// The leading segment of a part's output line, e.g. `part a: 12345`.
#[must_use]
pub(crate) fn part_line(part: Part, answer: impl Display) -> String {
    format!("part {}: {answer}", part.letter())
}

/// The informational line for a part the day does not implement.
///
/// Deliberately identical in `run` and `run --submit`: a day with only part a
/// written is a normal state, so the note stays informational and only the
/// parts actually submitted decide the exit code.
#[must_use]
pub(crate) fn not_implemented_line(part: Part) -> String {
    format!("part {}: not implemented yet", part.letter())
}

/// One requested part's answer, with "this day has no part b" kept distinct
/// from "part b ran and failed".
fn part_answer(part: Part, a: Answer, b: Option<Answer>) -> PartAnswer {
    match part {
        // `solve` only returns once part a succeeded, so it is always `Ok`.
        Part::A => PartAnswer::Computed(Ok(a)),
        Part::B => b.map_or(PartAnswer::NotImplemented, |answer| {
            PartAnswer::Computed(Ok(answer))
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::BufRead;

    // The stubs below keep the registry's signature, which is wider than what
    // these fixed answers need; `unnecessary_wraps` would rather they were not.
    #[allow(clippy::unnecessary_wraps)]
    fn solve_both(_input: &mut dyn BufRead) -> Result<Solved, AocError> {
        Ok((Answer::from(11), Some(Answer::from(22))))
    }

    #[allow(clippy::unnecessary_wraps)]
    fn solve_part_a_only(_input: &mut dyn BufRead) -> Result<Solved, AocError> {
        Ok((Answer::from(11), None))
    }

    fn solve_failing(_input: &mut dyn BufRead) -> Result<Solved, AocError> {
        Err(AocError::Parse("bad input".to_owned()))
    }

    fn entry(solve: aoc_framework::registry::SolveFn) -> DayEntry {
        DayEntry {
            year: 2025,
            day: 1,
            solve,
        }
    }

    #[test]
    fn requested_parts_come_back_in_request_order() {
        let answers =
            compute(&entry(solve_both), &[Part::A, Part::B], "ignored").expect("the stub solves");
        assert_eq!(answers.len(), 2);
        assert_eq!(answers[0].0, Part::A);
        assert!(matches!(
            &answers[0].1,
            PartAnswer::Computed(Ok(answer)) if *answer == "11"
        ));
        assert_eq!(answers[1].0, Part::B);
        assert!(matches!(
            &answers[1].1,
            PartAnswer::Computed(Ok(answer)) if *answer == "22"
        ));
    }

    #[test]
    fn a_single_requested_part_is_the_only_one_returned() {
        let answers = compute(&entry(solve_both), &[Part::B], "ignored").expect("the stub solves");
        assert_eq!(answers.len(), 1);
        assert_eq!(answers[0].0, Part::B);
        assert!(matches!(
            &answers[0].1,
            PartAnswer::Computed(Ok(answer)) if *answer == "22"
        ));
    }

    #[test]
    fn a_missing_part_b_is_reported_not_failed() {
        let answers = compute(&entry(solve_part_a_only), &[Part::A, Part::B], "ignored")
            .expect("the stub solves");
        assert!(matches!(
            &answers[0].1,
            PartAnswer::Computed(Ok(answer)) if *answer == "11"
        ));
        assert!(matches!(&answers[1].1, PartAnswer::NotImplemented));
    }

    #[test]
    fn a_solve_failure_is_returned_not_swallowed() {
        let err = compute(&entry(solve_failing), &[Part::A], "ignored")
            .expect_err("the stub fails to parse");
        assert!(err.to_string().contains("bad input"), "got {err}");
    }

    #[test]
    fn part_lines_are_labelled() {
        assert_eq!(part_line(Part::A, 12345), "part a: 12345");
        assert_eq!(part_line(Part::B, "x"), "part b: x");
    }

    #[test]
    fn a_missing_part_reads_as_information_not_an_error() {
        assert_eq!(not_implemented_line(Part::B), "part b: not implemented yet");
    }
}
