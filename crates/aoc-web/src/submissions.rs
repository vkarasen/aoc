//! Local record of the answers that were already accepted.
//!
//! Layout: `$XDG_STATE_HOME/aoc/submissions` (`~/.local/state/aoc/submissions`
//! on a default Linux/NixOS setup), one solved part per line:
//!
//! ```text
//! 9d1f0b4a8a1f6f2d0f3c1e5b7a9d2c4e 2024 1 a 1234
//! 9d1f0b4a8a1f6f2d0f3c1e5b7a9d2c4e 2024 1 b 5678
//! ```
//!
//! The key is `(fingerprint, year, day, part)`. The fingerprint is the md5 of
//! the puzzle *input*: the answer for a day depends on the input it was
//! computed from, so an answer derived from the example input must not count as
//! solved for the real input. Keying on `(year, day, part)` alone would report
//! an example answer as solved and then skip (or mis-submit) the real one.
//!
//! The answer is kept for the record; it is a string because a handful of days
//! answer with text (e.g. a coordinate) rather than a number. A solved part is
//! never submitted again, which keeps us off Advent of Code's rate limits (and
//! off "you already solved that" responses).

use std::collections::HashSet;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use directories::ProjectDirs;
use md5::{Digest, Md5};

use crate::cache::APP_NAME;
use crate::error::WebError;

/// File name (inside the XDG state dir) holding the solved parts.
pub const SUBMISSIONS_FILE_NAME: &str = "submissions";

/// The lowercase-hex md5 of a puzzle input.
///
/// This is the same value `md5sum` prints for the input file, which makes the
/// store easy to inspect by hand.
#[must_use]
pub fn fingerprint(input: &str) -> String {
    let digest = Md5::digest(input.as_bytes());
    format!("{digest:x}")
}

/// The parts that were already solved, keyed by
/// `(input fingerprint, year, day, part char)`.
///
/// The part is a plain `'a'`/`'b'` character rather than a CLI type so
/// `aoc-web` stays free of `crates/aoc`'s enums.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Submissions {
    solved: HashSet<(String, u16, u8, char)>,
}

impl Submissions {
    /// Reads the store for the current user.
    ///
    /// A missing or unreadable file is an empty store: this is a convenience
    /// guard, never something that should stop a run. Malformed lines are
    /// skipped silently.
    #[must_use]
    pub fn load() -> Self {
        match submissions_path() {
            Some(path) => Self::load_from(&path),
            None => Self::default(),
        }
    }

    /// Reads the store at an explicit path; see [`Submissions::load`].
    #[must_use]
    pub fn load_from(path: &Path) -> Self {
        let mut solved = HashSet::new();
        let Ok(contents) = fs::read_to_string(path) else {
            return Self { solved };
        };
        for line in contents.lines() {
            if let Some(key) = parse_line(line) {
                solved.insert(key);
            }
        }
        Self { solved }
    }

    /// Whether `part` (lowercase `'a'`/`'b'`) of `year` day `day` is solved for
    /// the input with this `fingerprint`.
    #[must_use]
    pub fn is_solved(&self, fingerprint: &str, year: u16, day: u8, part: char) -> bool {
        self.solved
            .contains(&(fingerprint.to_owned(), year, day, part))
    }

    /// Records a solved part and appends it to the store file.
    ///
    /// The in-memory set is updated even when the append fails, so a broken
    /// state directory does not turn into a resubmission in the same process.
    ///
    /// # Errors
    ///
    /// Returns [`WebError::Io`] when the store file cannot be created or
    /// appended to; the in-memory set is updated regardless.
    pub fn mark_solved(
        &mut self,
        fingerprint: &str,
        year: u16,
        day: u8,
        part: char,
        answer: &str,
    ) -> Result<(), WebError> {
        if let Some(path) = submissions_path() {
            self.mark_solved_in(&path, fingerprint, year, day, part, answer)
        } else {
            self.remember(fingerprint, year, day, part);
            Ok(())
        }
    }

    /// [`Submissions::mark_solved`] against an explicit path (tests use this to
    /// stay inside a temporary directory).
    ///
    /// # Errors
    ///
    /// Returns [`WebError::Io`] when `path` cannot be created or appended to.
    pub fn mark_solved_in(
        &mut self,
        path: &Path,
        fingerprint: &str,
        year: u16,
        day: u8,
        part: char,
        answer: &str,
    ) -> Result<(), WebError> {
        self.remember(fingerprint, year, day, part);
        append_to(path, fingerprint, year, day, part, answer)
    }

    fn remember(&mut self, fingerprint: &str, year: u16, day: u8, part: char) {
        self.solved
            .insert((fingerprint.to_owned(), year, day, part));
    }
}

/// Appends one solved-part record to `path`, creating parent directories.
fn append_to(
    path: &Path,
    fingerprint: &str,
    year: u16,
    day: u8,
    part: char,
    answer: &str,
) -> Result<(), WebError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)?;
    writeln!(file, "{fingerprint} {year} {day} {part} {answer}")?;
    Ok(())
}

/// Parses one store line into its key, or `None` when it is malformed.
///
/// The answer is not validated beyond being present; only the key matters.
fn parse_line(line: &str) -> Option<(String, u16, u8, char)> {
    let line = line.trim();
    if line.is_empty() {
        return None;
    }
    let mut fields = line.split_whitespace();
    let fingerprint = normalize_fingerprint(fields.next()?)?;
    let year = fields.next()?.parse().ok()?;
    let day = fields.next()?.parse().ok()?;
    let part = match fields.next()? {
        "a" | "A" => 'a',
        "b" | "B" => 'b',
        _ => return None,
    };
    fields.next()?;
    Some((fingerprint, year, day, part))
}

/// The canonical (lowercase) form of an md5 hex digest, or `None` if `raw` is
/// not 32 hex characters.
fn normalize_fingerprint(raw: &str) -> Option<String> {
    if raw.len() == 32 && raw.chars().all(|c| c.is_ascii_hexdigit()) {
        Some(raw.to_ascii_lowercase())
    } else {
        None
    }
}

/// `$XDG_STATE_HOME/aoc/submissions`, or `None` when no home directory is known.
#[must_use]
pub fn submissions_path() -> Option<PathBuf> {
    ProjectDirs::from("", "", APP_NAME).and_then(|dirs| {
        dirs.state_dir()
            .map(|state_dir| state_dir.join(SUBMISSIONS_FILE_NAME))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fingerprint-looking key for the tests; the value is irrelevant.
    const FP: &str = "2b0e6c4f1d8a7f3e5c9b0d2a4e6f8a1c";
    /// Another input's fingerprint, used to prove keys are input-specific.
    const OTHER_FP: &str = "00000000000000000000000000000000";

    /// A unique, not-yet-existing path inside a private temp directory.
    fn temp_store(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "aoc-web-submissions-{tag}-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = fs::remove_dir_all(&dir);
        dir.join("submissions")
    }

    #[test]
    fn fingerprint_is_stable_lowercase_hex() {
        let fp = fingerprint("1234\n");
        assert_eq!(fp.len(), 32, "got {fp}");
        assert!(
            fp.chars()
                .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c)),
            "not lowercase hex: {fp}"
        );
        // The same digest `md5sum` prints, so the store is inspectable by hand.
        assert_eq!(fp, "e7df7cd2ca07f4f1ab415d457a6e1c13");
        assert_eq!(fingerprint("1234\n"), fp, "fingerprint must be stable");
        assert_ne!(fingerprint("1235\n"), fp);
    }

    #[test]
    fn a_missing_file_loads_as_not_solved() {
        let path = temp_store("missing");
        let subs = Submissions::load_from(&path);
        assert!(!subs.is_solved(FP, 2024, 1, 'a'));
        assert!(!subs.is_solved(FP, 2024, 1, 'b'));
    }

    #[test]
    fn an_empty_file_loads_as_not_solved() {
        let path = temp_store("empty");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "").unwrap();
        let subs = Submissions::load_from(&path);
        assert!(!subs.is_solved(FP, 2024, 1, 'a'));
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn mark_solved_flips_is_solved() {
        let path = temp_store("mark");
        let mut subs = Submissions::load_from(&path);
        subs.mark_solved_in(&path, FP, 2024, 3, 'b', "42").unwrap();
        assert!(subs.is_solved(FP, 2024, 3, 'b'));
        assert!(!subs.is_solved(FP, 2024, 3, 'a'));
        assert!(!subs.is_solved(FP, 2024, 4, 'b'));
        assert!(!subs.is_solved(FP, 2023, 3, 'b'));
        assert!(
            !subs.is_solved(OTHER_FP, 2024, 3, 'b'),
            "a solved part must only count for the input it was solved on"
        );
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn a_written_store_roundtrips_through_load() {
        let path = temp_store("roundtrip");
        let mut subs = Submissions::load_from(&path);
        subs.mark_solved_in(&path, FP, 2024, 1, 'a', "1234")
            .unwrap();
        subs.mark_solved_in(&path, FP, 2024, 1, 'b', "5678")
            .unwrap();

        let reloaded = Submissions::load_from(&path);
        assert!(reloaded.is_solved(FP, 2024, 1, 'a'));
        assert!(reloaded.is_solved(FP, 2024, 1, 'b'));
        assert_eq!(reloaded, subs, "the reload should match what was written");

        let contents = fs::read_to_string(&path).unwrap();
        assert_eq!(
            contents,
            format!("{FP} 2024 1 a 1234\n{FP} 2024 1 b 5678\n")
        );
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn marking_is_idempotent_in_memory_and_appends_each_time() {
        let path = temp_store("append");
        let mut subs = Submissions::load_from(&path);
        subs.mark_solved_in(&path, FP, 2015, 25, 'a', "7").unwrap();
        subs.mark_solved_in(&path, FP, 2015, 25, 'a', "7").unwrap();
        assert!(subs.is_solved(FP, 2015, 25, 'a'));
        assert_eq!(fs::read_to_string(&path).unwrap().lines().count(), 2);
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn malformed_lines_are_ignored() {
        let path = temp_store("malformed");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(
            &path,
            format!(
                "{FP} 2024 2 a 99\n\
                 garbage\n\
                 \n\
                 {FP} 2024 2 c 5\n\
                 {FP} 2024 two a 5\n\
                 {FP} 2024 2 a notanumber\n\
                 {FP} 2024 2 b 12 extra\n\
                 {FP} 2024 2 B 43\n\
                 notahash 2024 2 a 1\n\
                 {} 2024 2 a 1\n",
                "0".repeat(31)
            ),
        )
        .unwrap();

        let subs = Submissions::load_from(&path);
        assert!(subs.is_solved(FP, 2024, 2, 'a'));
        assert!(subs.is_solved(FP, 2024, 2, 'b'));
        assert!(!subs.is_solved(FP, 2024, 3, 'a'));
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn store_path_ends_with_app_and_file() {
        let path = submissions_path().expect("test host has a home dir");
        assert!(path.ends_with("aoc/submissions"), "got {}", path.display());
    }
}
