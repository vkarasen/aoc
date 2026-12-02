//! The HTTP client: fetch inputs, cache them, submit answers.

use std::env;
use std::path::PathBuf;
use std::time::Duration;

use ureq::Agent;

use crate::cache;
use crate::error::WebError;
use crate::session::Session;

/// Default site root; tests never hit the network, so there is no override knob
/// beyond this constant (the CLI pass can grow one if it ever needs it).
pub const BASE_URL: &str = "https://adventofcode.com";

/// Environment variable to override the User-Agent.
pub const USER_AGENT_ENV_VAR: &str = "AOC_USER_AGENT";

/// AoC rejects requests with a default/unknown User-Agent, so be explicit.
pub const DEFAULT_USER_AGENT: &str = "github.com/vkarasen/aoc by vkarasen";

/// Seconds of patience for one whole request.
const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);

/// Outcome of submitting an answer, as far as the response HTML reveals it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SubmitOutcome {
    /// "That's the right answer!"
    Correct,
    /// Wrong answer; `Some(true)` = too high, `Some(false)` = too low,
    /// `None` = the page did not say.
    Incorrect { too_high: Option<bool> },
    /// Answering too soon: wait this many seconds before trying again.
    Wait { seconds: u64 },
    /// This level was already solved.
    AlreadySolved,
    /// Not solving the level that was actually asked for.
    WrongLevel,
    /// AoC asked us to stop hammering the endpoint.
    RateLimited,
    /// Unrecognised body; carries a short snippet for debugging.
    Unknown(String),
}

/// Talks to adventofcode.com with a single session cookie.
#[derive(Debug, Clone)]
pub struct Client {
    session: Session,
    agent: Agent,
    base_url: String,
}

impl Client {
    /// Builds a client with the default timeouts and User-Agent.
    pub fn new(session: Session) -> Self {
        let agent: Agent = Agent::config_builder()
            // Handle non-2xx ourselves: 400/404 on /input means "not released".
            .http_status_as_error(false)
            .user_agent(user_agent())
            .timeout_global(Some(REQUEST_TIMEOUT))
            .build()
            .into();
        Self {
            session,
            agent,
            base_url: BASE_URL.to_owned(),
        }
    }

    /// Builds a client from `AOC_SESSION` / `~/.config/aoc/session`.
    pub fn from_env() -> Result<Self, WebError> {
        Ok(Self::new(Session::load_required()?))
    }

    /// The session in use.
    pub fn session(&self) -> &Session {
        &self.session
    }

    /// Downloads the puzzle input for `year`/`day` (no caching).
    ///
    /// The trailing newline AoC appends is stripped, which is what puzzle
    /// parsers want.
    pub fn fetch_input(&self, year: u16, day: u8) -> Result<String, WebError> {
        check_day(day)?;
        let url = format!("{}/{year}/day/{day}/input", self.base_url);
        let response = self
            .agent
            .get(&url)
            .header("Cookie", self.cookie())
            .call()
            .map_err(|err| WebError::Transport(err.to_string()))?;
        let status = response.status().as_u16();
        match status {
            200 => {
                let body = read_body(response)?;
                Ok(trim_trailing_newline(&body).to_owned())
            }
            400 | 404 => Err(WebError::NotReleased),
            other => Err(WebError::Http { status: other, url }),
        }
    }

    /// Returns the cached input path, downloading and caching on a miss.
    pub fn ensure_input(&self, year: u16, day: u8) -> Result<PathBuf, WebError> {
        check_day(day)?;
        let path = cache::input_path(year, day);
        if path.is_file() {
            return Ok(path);
        }
        let input = self.fetch_input(year, day)?;
        cache::write_cached(year, day, &input)
    }

    /// Submits `answer` for part `level` (1 or 2) and classifies the response.
    pub fn submit(
        &self,
        year: u16,
        day: u8,
        level: u8,
        answer: &str,
    ) -> Result<SubmitOutcome, WebError> {
        check_day(day)?;
        if !(1..=2).contains(&level) {
            return Err(WebError::InvalidLevel(level));
        }
        let url = format!("{}/{year}/day/{day}/answer", self.base_url);
        let level = level.to_string();
        let response = self
            .agent
            .post(&url)
            .header("Cookie", self.cookie())
            .header("Content-Type", "application/x-www-form-urlencoded")
            .send_form([("level", level.as_str()), ("answer", answer)])
            .map_err(|err| WebError::Transport(err.to_string()))?;
        let status = response.status().as_u16();
        match status {
            200 | 400 | 404 => {
                let body = read_body(response)?;
                Ok(parse_submit_outcome(&body))
            }
            other => Err(WebError::Http { status: other, url }),
        }
    }

    fn cookie(&self) -> String {
        format!("session={}", self.session.token())
    }
}

/// Validates the 1..=25 day range AoC uses.
fn check_day(day: u8) -> Result<(), WebError> {
    if (1..=25).contains(&day) {
        Ok(())
    } else {
        Err(WebError::InvalidDay(day))
    }
}

/// Reads a response body as UTF-8 text.
fn read_body(mut response: ureq::http::Response<ureq::Body>) -> Result<String, WebError> {
    response
        .body_mut()
        .read_to_string()
        .map_err(|err| WebError::Transport(err.to_string()))
}

fn trim_trailing_newline(body: &str) -> &str {
    body.trim_end_matches(['\n', '\r'])
}

/// User-Agent, overridable via `AOC_USER_AGENT`.
pub fn user_agent() -> String {
    env::var(USER_AGENT_ENV_VAR)
        .ok()
        .map(|ua| ua.trim().to_owned())
        .filter(|ua| !ua.is_empty())
        .unwrap_or_else(|| DEFAULT_USER_AGENT.to_owned())
}

/// Classifies a `/answer` response body by scanning for AoC's marker phrases.
///
/// Order matters: "You don't seem to be solving the right level. Did you
/// already complete it?" contains a completion marker, so the level check runs
/// first.
pub fn parse_submit_outcome(body: &str) -> SubmitOutcome {
    let normalized = normalize(body);
    let lower = normalized.to_lowercase();

    if lower.contains("that's the right answer") {
        return SubmitOutcome::Correct;
    }
    if lower.contains("too recently") || lower.contains("left to wait") {
        return SubmitOutcome::Wait {
            seconds: parse_wait_seconds(&lower),
        };
    }
    if lower.contains("not the right answer") {
        let too_high = if lower.contains("too high") {
            Some(true)
        } else if lower.contains("too low") {
            Some(false)
        } else {
            None
        };
        return SubmitOutcome::Incorrect { too_high };
    }
    if lower.contains("right level") || lower.contains("don't seem to be solving") {
        return SubmitOutcome::WrongLevel;
    }
    if lower.contains("already complete") || lower.contains("already solved") {
        return SubmitOutcome::AlreadySolved;
    }
    if lower.contains("repeatedly request") {
        return SubmitOutcome::RateLimited;
    }
    SubmitOutcome::Unknown(snippet(&normalized))
}

/// Undoes the handful of HTML entities AoC uses inside `<main>`.
fn normalize(body: &str) -> String {
    body.replace("&#39;", "'")
        .replace("&apos;", "'")
        .replace("&rsquo;", "'")
        .replace("&#x27;", "'")
}

/// A short single-line excerpt for [`SubmitOutcome::Unknown`].
fn snippet(body: &str) -> String {
    let flattened = body.split_whitespace().collect::<Vec<_>>().join(" ");
    if flattened.chars().count() <= 200 {
        return flattened;
    }
    let cut: String = flattened.chars().take(200).collect();
    format!("{cut}…")
}

/// Best-effort extraction of "You have 5m 3s left to wait" → 303 seconds.
///
/// Anything unparseable falls back to a minute, which is AoC's own floor for
/// repeat submissions.
fn parse_wait_seconds(lower: &str) -> u64 {
    const FALLBACK: u64 = 60;
    let Some(anchor) = lower.find("left to wait") else {
        return FALLBACK;
    };
    // Look at the 80 bytes preceding the phrase; angle brackets become spaces so
    // that "<b>5m" still splits into a usable "5m" token.
    let start = anchor.saturating_sub(80);
    let window: String = lower[start..anchor]
        .chars()
        .map(|c| if c == '<' || c == '>' { ' ' } else { c })
        .collect();

    let mut total = 0u64;
    for token in window.split_whitespace() {
        if let Some(seconds) = parse_duration_token(token) {
            total += seconds;
        }
    }
    if total == 0 {
        FALLBACK
    } else {
        total
    }
}

/// Parses one `<n>h` / `<n>m` / `<n>s` token into seconds.
fn parse_duration_token(token: &str) -> Option<u64> {
    let digits_end = token.find(|c: char| !c.is_ascii_digit())?;
    if digits_end == 0 {
        return None;
    }
    let value: u64 = token[..digits_end].parse().ok()?;
    let unit = token[digits_end..].trim_end_matches([',', '.', ';']);
    let multiplier = match unit {
        "h" => 3600,
        "m" => 60,
        "s" => 1,
        _ => return None,
    };
    Some(value * multiplier)
}

/// The most recent puzzle that is guaranteed to be released, given today's date
/// as `(year, month, day)`.
///
/// During December the current day is the newest puzzle, capped at the 25th;
/// any other month means December is over, so the whole of the previous year is
/// available.
pub fn latest_released(today: (u32, u32, u32)) -> (u16, u8) {
    let (year, month, day) = today;
    if month == 12 {
        (year as u16, day.min(25) as u8)
    } else {
        ((year - 1) as u16, 25)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case(
        "<main><p>That's the right answer! You are <b>one star</b> closer to saving Christmas.</p></main>",
        SubmitOutcome::Correct
    )]
    #[case(
        "<main><article><p>That&#39;s the right answer! You are one star closer.</p></article></main>",
        SubmitOutcome::Correct
    )]
    #[case(
        "<main><p>That's not the right answer; your answer is too high.</p></main>",
        SubmitOutcome::Incorrect { too_high: Some(true) }
    )]
    #[case(
        "<main><p>That's not the right answer; your answer is too low.</p></main>",
        SubmitOutcome::Incorrect { too_high: Some(false) }
    )]
    #[case(
        "<main><p>That's not the right answer.</p></main>",
        SubmitOutcome::Incorrect { too_high: None }
    )]
    #[case(
        "<main><p>You gave an answer too recently; you have 5m 3s left to wait.</p></main>",
        SubmitOutcome::Wait { seconds: 303 }
    )]
    #[case(
        "<main><p>You gave an answer too recently; you have <b>1m 12s</b> left to wait.</p></main>",
        SubmitOutcome::Wait { seconds: 72 }
    )]
    #[case(
        "<main><p>You gave an answer too recently; you have 42s left to wait.</p></main>",
        SubmitOutcome::Wait { seconds: 42 }
    )]
    #[case(
        "<main><p>You gave an answer too recently; please wait a while.</p></main>",
        SubmitOutcome::Wait { seconds: 60 }
    )]
    #[case(
        "<main><p>You don't seem to be solving the right level. Did you already complete it?</p></main>",
        SubmitOutcome::WrongLevel
    )]
    #[case(
        "<main><p>You already completed it, go have a snack.</p></main>",
        SubmitOutcome::AlreadySolved
    )]
    #[case(
        "<main><p>Please don't repeatedly request this endpoint before it unlocks!</p></main>",
        SubmitOutcome::RateLimited
    )]
    fn parses_markers(#[case] body: &str, #[case] expected: SubmitOutcome) {
        assert_eq!(parse_submit_outcome(body), expected);
    }

    #[test]
    fn unknown_bodies_carry_a_snippet() {
        let outcome = parse_submit_outcome("<html><body>gremlins</body></html>");
        let SubmitOutcome::Unknown(snippet) = outcome else {
            panic!("expected Unknown, got {outcome:?}");
        };
        assert!(snippet.contains("gremlins"), "got {snippet}");
    }

    #[test]
    fn long_unknown_bodies_are_truncated() {
        let body = "x".repeat(500);
        let SubmitOutcome::Unknown(snippet) = parse_submit_outcome(&body) else {
            panic!("expected Unknown");
        };
        assert!(
            snippet.chars().count() <= 201,
            "got {} chars",
            snippet.chars().count()
        );
    }

    #[rstest]
    #[case((2024, 12, 1), (2024, 1))]
    #[case((2024, 12, 13), (2024, 13))]
    #[case((2024, 12, 25), (2024, 25))]
    #[case((2024, 12, 26), (2024, 25))]
    #[case((2024, 12, 31), (2024, 25))]
    #[case((2025, 1, 1), (2024, 25))]
    #[case((2025, 11, 30), (2024, 25))]
    fn latest_released_boundaries(#[case] today: (u32, u32, u32), #[case] expected: (u16, u8)) {
        assert_eq!(latest_released(today), expected);
    }

    #[test]
    fn invalid_days_are_rejected_before_any_request() {
        let client = Client::new(Session::new("token"));
        assert!(matches!(
            client.fetch_input(2024, 0),
            Err(WebError::InvalidDay(0))
        ));
        assert!(matches!(
            client.fetch_input(2024, 26),
            Err(WebError::InvalidDay(26))
        ));
        assert!(matches!(
            client.ensure_input(2024, 26),
            Err(WebError::InvalidDay(26))
        ));
        assert!(matches!(
            client.submit(2024, 0, 1, "x"),
            Err(WebError::InvalidDay(0))
        ));
    }

    #[test]
    fn invalid_levels_are_rejected_before_any_request() {
        let client = Client::new(Session::new("token"));
        assert!(matches!(
            client.submit(2024, 1, 3, "x"),
            Err(WebError::InvalidLevel(3))
        ));
    }

    #[test]
    fn cookie_header_shape() {
        let client = Client::new(Session::new("abc123"));
        assert_eq!(client.cookie(), "session=abc123");
    }

    #[test]
    fn default_user_agent_is_descriptive() {
        // The env var is not set in tests, so the default applies.
        if env::var(USER_AGENT_ENV_VAR).is_err() {
            assert_eq!(user_agent(), DEFAULT_USER_AGENT);
            assert!(DEFAULT_USER_AGENT.contains("github.com/"));
        }
    }
}
