//! Which (year, day) a command should work on, and the registry entries for it.

use aoc_solutions::error::AocError;
use aoc_solutions::registry::{self, DayEntry};

use miette::Result;

/// The (year, day) `run`/`--tui` should use: the given values, or the newest
/// registered solution for whatever was left out.
pub(crate) fn resolve_run_target(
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
pub(crate) fn resolve_released_target(
    year: Option<u16>,
    day: Option<u8>,
    today: (i32, u8, u8),
) -> (u16, u8) {
    let (today_year, today_month, today_day) = today;
    let (latest_year, latest_day) = aoc_web::latest_released((
        // A date's year is never negative; `cast_unsigned` is the sign-agnostic
        // conversion clippy asks for here.
        today_year.cast_unsigned(),
        u32::from(today_month),
        u32::from(today_day),
    ));
    (year.unwrap_or(latest_year), day.unwrap_or(latest_day))
}

/// Today, as the user's calendar sees it: `(year, month, day)` from local time,
/// falling back to UTC when the local offset cannot be determined.
///
/// `AoC` unlocks puzzles at 05:00 UTC (midnight EST), so a UTC date lags the local
/// date for everyone east of UTC; the default should follow the user's day.
pub(crate) fn today() -> (i32, u8, u8) {
    let now = time::OffsetDateTime::now_local().unwrap_or_else(|_| time::OffsetDateTime::now_utc());
    (now.year(), u8::from(now.month()), now.day())
}

fn no_solutions(message: impl Into<String>) -> AocError {
    let message: String = message.into();
    AocError::Other(message.into())
}

pub(crate) fn lookup_day(year: u16, day: u8) -> Result<&'static DayEntry> {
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
    Err(miette::Report::msg(format!(
        "no solution registered for year {year}, day {day}. Available (year, day): {available}"
    )))
}

pub(crate) fn lookup_visualizer(year: u16, day: u8) -> Result<&'static registry::VisualizerEntry> {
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
    Err(miette::Report::msg(format!(
        "no visualizer registered for year {year}, day {day}. Available (year, day): {available}"
    )))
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

#[cfg(test)]
mod tests {
    use super::*;
    use aoc_solutions::prelude::Answer;
    use rstest::rstest;

    // The stub stands in for a `DayEntry.part_a` function pointer
    // (`fn(&str) -> Result<Answer, AocError>`), so the `Result` is dictated by
    // the type under test, not by anything this function does.
    #[expect(
        clippy::unnecessary_wraps,
        reason = "signature must match the `DayEntry::part_a` function pointer type"
    )]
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
}
