//! `aoc problem`: fetch a day's description and cache it as Markdown.
//!
//! Part One is public, so this works without a session: with no cookie the cache
//! is served when it is there and filled anonymously when it is not. With a
//! cookie the page is always refetched, because that is the only way to pick up
//! Part Two once Part One has been answered.

use aoc_web::Client;

use miette::{Result, WrapErr};

use crate::cli::ProblemArgs;
use crate::resolve::{resolve_released_target, today};
use crate::session::{optional_session, web_error};

pub(crate) fn problem(args: &ProblemArgs) -> Result<()> {
    let (year, day) = resolve_released_target(args.year, args.day, today());

    // The session is optional here, so a missing or expired cookie cannot get in
    // the way of Part One; the client's cache rule decides what that means for
    // the cached file.
    let client = Client::with_session(optional_session().cloned());
    let path = client
        .ensure_problem(year, day)
        .map_err(|err| web_error(err, year, day))
        .with_context(|| format!("could not fetch the description for {year} day {day}"))?;

    // Just the path: the description is read from the cache by whoever asked.
    println!("{}", path.display());
    Ok(())
}
