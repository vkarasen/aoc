//! Computing a day's answers: the requested parts run concurrently and come back
//! in request order.
//!
//! The registry stores each part as a plain `fn(&str)` pointer, and both work
//! off the same read-only input, so the parts are independent of each other: a
//! run can scatter them across two threads and gather the results afterwards.
//! Printing and submitting stay sequential, so part b is still only reported
//! (and only submitted) after part a.

use std::fmt::Display;
use std::thread;

use aoc_solutions::prelude::{Answer, AocError};
use aoc_solutions::registry::DayEntry;

use crate::cli::Part;

/// What computing one requested part produced.
#[derive(Debug)]
pub(crate) enum PartAnswer {
    /// The day's solution has no part b at all (`part_b` returned `None`).
    NotImplemented,
    /// The part's solver ran; this is what it returned.
    Computed(Result<Answer, AocError>),
}

/// Computes the requested parts concurrently, returning them in request order.
///
/// The input is only shared by reference: neither solver can observe or disturb
/// the other, and no copy of the puzzle input is made.
#[must_use]
pub(crate) fn compute(entry: &DayEntry, parts: &[Part], input: &str) -> Vec<(Part, PartAnswer)> {
    thread::scope(|scope| {
        // Spawning both before joining either is what makes them concurrent.
        let handles: Vec<(Part, thread::ScopedJoinHandle<'_, PartAnswer>)> = parts
            .iter()
            .map(|&part| (part, scope.spawn(move || solve(entry, part, input))))
            .collect();

        handles
            .into_iter()
            .map(|(part, handle)| (part, join(handle)))
            .collect()
    })
}

/// The leading segment of a part's output line, e.g. `part a: 12345`.
#[must_use]
pub(crate) fn part_line(part: Part, answer: impl Display) -> String {
    format!("part {}: {answer}", part.letter())
}

/// One part's solver, with "this day has no part b" folded into the result.
fn solve(entry: &DayEntry, part: Part, input: &str) -> PartAnswer {
    match part {
        Part::A => PartAnswer::Computed((entry.part_a)(input)),
        Part::B => (entry.part_b)(input).map_or(PartAnswer::NotImplemented, PartAnswer::Computed),
    }
}

/// Unwraps a solver thread, resuming its panic on the calling thread.
///
/// A panicking solver must fail the run loudly and with its own message, which
/// is what a direct call would have done; swallowing it into a "thread panicked"
/// answer would hide the real cause.
fn join(handle: thread::ScopedJoinHandle<'_, PartAnswer>) -> PartAnswer {
    match handle.join() {
        Ok(answer) => answer,
        Err(panic) => std::panic::resume_unwind(panic),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // The stubs below keep the registry's signatures, which are wider than what
    // these fixed answers need; `unnecessary_wraps` would rather they were not.
    #[allow(clippy::unnecessary_wraps)]
    fn part_a(_input: &str) -> Result<Answer, AocError> {
        Ok(11)
    }

    #[allow(clippy::unnecessary_wraps)]
    fn part_b(_input: &str) -> Option<Result<Answer, AocError>> {
        Some(Ok(22))
    }

    #[allow(clippy::unnecessary_wraps)]
    fn part_b_missing(_input: &str) -> Option<Result<Answer, AocError>> {
        None
    }

    fn entry(part_b: fn(&str) -> Option<Result<Answer, AocError>>) -> DayEntry {
        DayEntry {
            year: 2025,
            day: 1,
            part_a,
            part_b,
        }
    }

    #[test]
    fn requested_parts_come_back_in_request_order() {
        let answers = compute(&entry(part_b), &[Part::A, Part::B], "ignored");
        assert_eq!(answers.len(), 2);
        assert_eq!(answers[0].0, Part::A);
        assert!(matches!(&answers[0].1, PartAnswer::Computed(Ok(11))));
        assert_eq!(answers[1].0, Part::B);
        assert!(matches!(&answers[1].1, PartAnswer::Computed(Ok(22))));
    }

    #[test]
    fn a_single_requested_part_is_the_only_one_computed() {
        let answers = compute(&entry(part_b), &[Part::B], "ignored");
        assert_eq!(answers.len(), 1);
        assert_eq!(answers[0].0, Part::B);
        assert!(matches!(&answers[0].1, PartAnswer::Computed(Ok(22))));
    }

    #[test]
    fn a_missing_part_b_is_reported_not_failed() {
        let answers = compute(&entry(part_b_missing), &[Part::A, Part::B], "ignored");
        assert!(matches!(&answers[0].1, PartAnswer::Computed(Ok(11))));
        assert!(matches!(&answers[1].1, PartAnswer::NotImplemented));
    }

    #[test]
    fn part_lines_are_labelled() {
        assert_eq!(part_line(Part::A, 12345), "part a: 12345");
        assert_eq!(part_line(Part::B, "x"), "part b: x");
    }
}
