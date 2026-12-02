//! On-disk cache for puzzle inputs.
//!
//! Layout: `$XDG_CACHE_HOME/aoc/inputs/{year}/day{day:02}.txt`, e.g.
//! `~/.cache/aoc/inputs/2024/day07.txt`.

use std::fs;
use std::path::{Path, PathBuf};

use directories::ProjectDirs;

use crate::error::WebError;

/// Application directory name shared by the cache and config lookups.
pub const APP_NAME: &str = "aoc";

/// Root of the cache tree (`$XDG_CACHE_HOME/aoc`).
///
/// Falls back to `.cache/aoc` relative to the working directory on hosts with
/// no home directory at all, which keeps the crate usable in odd sandboxes.
pub fn cache_root() -> PathBuf {
    ProjectDirs::from("", "", APP_NAME)
        .map(|dirs| dirs.cache_dir().to_path_buf())
        .unwrap_or_else(|| PathBuf::from(".cache").join(APP_NAME))
}

/// Directory holding the inputs for one year.
pub fn inputs_dir(year: u16) -> PathBuf {
    cache_root().join("inputs").join(year.to_string())
}

/// Cache path for one puzzle input: `.../aoc/inputs/{year}/day{day:02}.txt`.
///
/// The day is zero-padded, so day 7 of 2024 lives in `day07.txt`.
pub fn input_path(year: u16, day: u8) -> PathBuf {
    inputs_dir(year).join(format!("day{day:02}.txt"))
}

/// Reads a cached input, if it exists and is valid UTF-8.
///
/// IO errors other than "not found" are swallowed: the cache is a pure
/// optimisation, so a miss is always a signal to fetch again.
pub fn read_cached(year: u16, day: u8) -> Option<String> {
    fs::read_to_string(input_path(year, day)).ok()
}

/// Writes an input to the cache, creating parent directories as needed.
///
/// Returns the path written, which is what callers hand back to the puzzle
/// runners.
pub fn write_cached(year: u16, day: u8, contents: &str) -> Result<PathBuf, WebError> {
    let path = input_path(year, day);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&path, contents)?;
    Ok(path)
}

/// Removes a cached input; `Ok(true)` when something was deleted.
pub fn clear_cached(year: u16, day: u8) -> Result<bool, WebError> {
    match fs::remove_file(input_path(year, day)) {
        Ok(()) => Ok(true),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(err) => Err(err.into()),
    }
}

/// Joins a custom cache root with the input layout.
///
/// [`input_path`] is this with [`cache_root`] filled in; tests use it to point
/// the layout at a temporary directory without touching the environment.
pub fn input_path_in(root: &Path, year: u16, day: u8) -> PathBuf {
    root.join("inputs")
        .join(year.to_string())
        .join(format!("day{day:02}.txt"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_path_zero_pads_the_day() {
        let path = input_path(2024, 1);
        assert!(
            path.ends_with("aoc/inputs/2024/day01.txt"),
            "got {}",
            path.display()
        );
        assert_eq!(path.file_name().unwrap().to_string_lossy(), "day01.txt");
    }

    #[test]
    fn input_path_keeps_two_digit_days() {
        let path = input_path(2015, 25);
        assert!(
            path.ends_with("aoc/inputs/2015/day25.txt"),
            "got {}",
            path.display()
        );
    }

    #[test]
    fn input_path_is_year_scoped() {
        assert_ne!(input_path(2023, 3), input_path(2024, 3));
        assert!(input_path(2023, 3).to_string_lossy().contains("/2023/"));
    }

    #[test]
    fn input_path_in_matches_input_path_tail() {
        let root = Path::new("/tmp/cache-root");
        let path = input_path_in(root, 2024, 9);
        assert_eq!(path, PathBuf::from("/tmp/cache-root/inputs/2024/day09.txt"));
    }

    #[test]
    fn write_then_read_roundtrip_in_temp_root() {
        let root = std::env::temp_dir().join(format!("aoc-web-cache-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let path = input_path_in(&root, 2024, 12);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "1\n2\n3\n").unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "1\n2\n3\n");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn read_cached_misses_for_a_far_future_day() {
        // Nothing should ever be cached for 9999/day 25.
        assert_eq!(read_cached(9999, 25), None);
    }
}
