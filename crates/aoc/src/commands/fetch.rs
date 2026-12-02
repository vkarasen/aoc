//! `aoc fetch`: download a day's puzzle input into the cache.

use aoc_web::{cache, Client};

use miette::{Result, WrapErr};

use crate::cli::FetchArgs;
use crate::resolve::{resolve_released_target, today};
use crate::session::{session, web_error};

pub(crate) fn fetch(args: &FetchArgs) -> Result<()> {
    let (year, day) = resolve_released_target(args.year, args.day, today());

    // A hit is answered without a session: the cache is local, so fetching it
    // must work when the cookie is gone or Advent of Code is unreachable.
    let cached = cache::input_path(year, day);
    if cached.is_file() {
        println!("{} (already cached)", cached.display());
        return Ok(());
    }

    let client = Client::new(session()?.clone());
    let path = client
        .ensure_input(year, day)
        .map_err(|err| web_error(err, year, day))
        .with_context(|| format!("could not fetch the input for {year} day {day}"))?;
    println!("{} (downloaded {year} day {day})", path.display());
    Ok(())
}
