//! The puzzle input for a day: the `-i` file/directory, or the input cache.

use std::path::{Path, PathBuf};

use aoc_web::{cache, Client};

use miette::{IntoDiagnostic, Result, WrapErr};

use crate::session::{session, web_error};

/// The input for a run that will submit: validated against the session, and
/// refetched only when a different session filled the cache.
///
/// `--submit` is the one `run` path where answers travel back to `AoC`, so the
/// input has to belong to the session that will submit them. [`prepare_submit`]
/// checks the cookie, clears the cache when it changed hands since the last
/// submit, and otherwise reuses it; a cache cleared by that check is refilled
/// here.
///
/// [`prepare_submit`]: aoc_web::Client::prepare_submit
pub(crate) fn submit_input(year: u16, day: u8) -> Result<String> {
    let client = Client::new(session()?.clone());
    let path = client
        .prepare_submit(year, day)
        .map_err(|err| web_error(err, year, day))
        .with_context(|| format!("could not prepare the input for {year} day {day}"))?;

    std::fs::read_to_string(&path)
        .into_diagnostic()
        .with_context(|| format!("failed to read input file {}", path.display()))
}

/// The puzzle input for `year`/`day`: the `-i` file/directory when given, and
/// the input cache (fetching on a miss) otherwise.
pub(crate) fn resolve_input(input: Option<&Path>, year: u16, day: u8) -> Result<String> {
    let path = match input {
        Some(path) => input_file_path(path, day),
        None => cached_input_path(year, day)?,
    };

    std::fs::read_to_string(&path)
        .into_diagnostic()
        .with_context(|| format!("failed to read input file {}", path.display()))
}

/// The cached input path for `year`/`day`, fetching on a miss.
///
/// The session is only touched when something actually has to be downloaded, so
/// a cached day keeps working with no cookie and no network.
pub(crate) fn cached_input_path(year: u16, day: u8) -> Result<PathBuf> {
    let cached = cache::input_path(year, day);
    if cached.is_file() {
        return Ok(cached);
    }
    let client = Client::new(session()?.clone());
    client
        .ensure_input(year, day)
        .map_err(|err| web_error(err, year, day))
        .with_context(|| format!("could not load the input for {year} day {day}"))
}

/// A directory means "the conventional layout": `<dir>/dayNN.txt`.
pub(crate) fn input_file_path(path: &Path, day: u8) -> PathBuf {
    if path.is_dir() {
        path.join(format!("day{day:02}")).with_extension("txt")
    } else {
        path.to_path_buf()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_directory_paths_are_padded() {
        let dir = std::env::temp_dir().join(format!("aoc-cli-input-dir-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("create the temp dir");
        assert_eq!(
            input_file_path(&dir, 7),
            dir.join("day07.txt"),
            "a directory means <dir>/dayNN.txt"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn input_file_paths_are_used_as_given() {
        let file = Path::new("/tmp/puzzle.txt");
        assert_eq!(input_file_path(file, 7), PathBuf::from("/tmp/puzzle.txt"));
    }

    #[test]
    fn missing_input_files_produce_a_contextual_error() {
        let err = resolve_input(Some(Path::new("/nonexistent")), 2024, 1)
            .expect_err("/nonexistent does not exist");
        let rendered = format!("{err:?}");
        assert!(
            rendered.contains("failed to read input file /nonexistent"),
            "got {rendered}"
        );
    }
}
