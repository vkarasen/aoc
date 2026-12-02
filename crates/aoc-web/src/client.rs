//! The HTTP client: fetch inputs, cache them, submit answers.

use std::env;
use std::path::PathBuf;
use std::time::Duration;

use ureq::{Agent, RequestBuilder};

use crate::cache;
use crate::error::WebError;
use crate::problem;
use crate::session::Session;

/// Default site root; tests never hit the network, so there is no override knob
/// beyond this constant (the CLI pass can grow one if it ever needs it).
pub const BASE_URL: &str = "https://adventofcode.com";

/// Environment variable to override the User-Agent.
pub const USER_AGENT_ENV_VAR: &str = "AOC_USER_AGENT";

/// `AoC` rejects requests with a default/unknown User-Agent, so be explicit.
///
/// `AoC`'s etiquette asks for a way to reach you (a link or an address); append
/// one here, or set [`USER_AGENT_ENV_VAR`] to override it per run.
pub const DEFAULT_USER_AGENT: &str = "github.com/vkarasen/aoc by vkarasen";

/// Seconds of patience for one whole request.
const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);

/// The light page used as a session liveness probe: `/settings` is a few KB of
/// HTML, not an input download.
const SESSION_CHECK_PATH: &str = "/settings";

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
    /// `AoC` asked us to stop hammering the endpoint.
    RateLimited,
    /// Unrecognised body; carries a short snippet for debugging.
    Unknown(String),
}

/// Talks to adventofcode.com, with a session cookie when there is one.
///
/// The session is optional because the day page serves Part One to anonymous
/// callers (see [`Client::fetch_problem`]); everything that needs an account
/// builds the client with [`Client::new`] or [`Client::from_env`] and lets the
/// missing cookie surface as [`WebError::SessionInvalid`] or
/// [`WebError::NotReleased`] where it matters.
#[derive(Debug, Clone)]
pub struct Client {
    session: Option<Session>,
    agent: Agent,
    base_url: String,
}

impl Client {
    /// Builds a client with the default timeouts and User-Agent.
    #[must_use]
    pub fn new(session: Session) -> Self {
        Self::with_session(Some(session))
    }

    /// Builds a client that sends no cookie at all.
    ///
    /// Only useful for the pages Advent of Code serves to the public — the day
    /// description — where a stale cookie would be worse than none.
    #[must_use]
    pub fn anonymous() -> Self {
        Self::with_session(None)
    }

    /// Builds a client with whatever session was available, if any.
    #[must_use]
    pub fn with_session(session: Option<Session>) -> Self {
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
    ///
    /// # Errors
    ///
    /// Returns [`WebError::MissingSession`] when neither the environment variable
    /// nor the session file yields a usable token.
    pub fn from_env() -> Result<Self, WebError> {
        Ok(Self::new(Session::load_required()?))
    }

    /// The session in use, if the client has one.
    #[must_use]
    pub fn session(&self) -> Option<&Session> {
        self.session.as_ref()
    }

    /// Downloads the puzzle input for `year`/`day` (no caching).
    ///
    /// The body is returned verbatim, exactly as served by `AoC` — including
    /// the single trailing newline. Any trailing-newline handling is the
    /// parser's concern.
    ///
    /// # Errors
    ///
    /// Returns [`WebError::InvalidDay`] outside `1..=25`,
    /// [`WebError::NotReleased`] when the puzzle is not out yet,
    /// [`WebError::Transport`] on a connection failure, and [`WebError::Http`]
    /// for any other status.
    pub fn fetch_input(&self, year: u16, day: u8) -> Result<String, WebError> {
        check_day(day)?;
        let url = format!("{}/{year}/day/{day}/input", self.base_url);
        let response = self
            .get(&url)
            .call()
            .map_err(|err| WebError::Transport(err.to_string()))?;
        let status = response.status().as_u16();
        match status {
            200 => read_body(response),
            400 | 404 => Err(WebError::NotReleased),
            other => Err(WebError::Http { status: other, url }),
        }
    }

    /// Downloads the day page and returns its description as Markdown (no
    /// caching).
    ///
    /// The day page is public: without a session it carries Part One, and with a
    /// session that has already solved Part One it carries Part Two as well. That
    /// is why the cookie is attached only when the client has one.
    ///
    /// # Errors
    ///
    /// Returns [`WebError::InvalidDay`] outside `1..=25`,
    /// [`WebError::NotReleased`] when the puzzle is not out yet,
    /// [`WebError::Parse`] when the page has no description block (a login
    /// redirect, say), [`WebError::Transport`] on a connection failure, and
    /// [`WebError::Http`] for any other status.
    pub fn fetch_problem(&self, year: u16, day: u8) -> Result<String, WebError> {
        check_day(day)?;
        let url = format!("{}/{year}/day/{day}", self.base_url);
        let response = self
            .get(&url)
            .call()
            .map_err(|err| WebError::Transport(err.to_string()))?;
        let status = response.status().as_u16();
        match status {
            200 => {
                let body = read_body(response)?;
                problem::articles_to_markdown(&body)
            }
            400 | 404 => Err(WebError::NotReleased),
            other => Err(WebError::Http { status: other, url }),
        }
    }

    /// Returns the cached description path, fetching it when the cache cannot
    /// answer.
    ///
    /// The rule is [`should_serve_cached_problem`]: an anonymous client is happy
    /// with a cached file (that is what makes `aoc problem` work offline), while a
    /// client with a session always refetches, because only the live page can
    /// gain Part Two once Part One is answered.
    ///
    /// # Errors
    ///
    /// Propagates everything [`Client::fetch_problem`] can return, plus whatever
    /// [`cache::write_cached_problem`] reports when the cache is unusable.
    pub fn ensure_problem(&self, year: u16, day: u8) -> Result<PathBuf, WebError> {
        check_day(day)?;
        let path = cache::problem_path(year, day);
        if should_serve_cached_problem(self.session.is_some(), path.is_file()) {
            return Ok(path);
        }
        let markdown = self.fetch_problem(year, day)?;
        cache::write_cached_problem(year, day, &markdown)
    }

    /// Returns the cached input path, downloading and caching on a miss.
    ///
    /// Purely cache-hit-or-fetch: a hit needs neither a session nor a network
    /// round trip, which is what keeps `run`/`fetch` working offline. Proving
    /// that the cookie still works is [`Client::check_session`]'s job, called
    /// only where the remote side actually matters.
    ///
    /// # Errors
    ///
    /// Propagates everything [`Client::fetch_input`] can return, plus whatever
    /// [`cache::write_cached`] reports when the cache directory is unusable.
    pub fn ensure_input(&self, year: u16, day: u8) -> Result<PathBuf, WebError> {
        check_day(day)?;
        let path = cache::input_path(year, day);
        if path.is_file() {
            return Ok(path);
        }
        let input = self.fetch_input(year, day)?;
        cache::write_cached(year, day, &input)
    }

    /// Proves the session cookie is still accepted by adventofcode.com.
    ///
    /// Fetches `/settings` — a few KB of HTML, nothing like a puzzle input —
    /// and maps its status through `classify_session_status`. Measured against
    /// the live site: a working cookie gets 200, a bogus or expired one gets
    /// 500, and no cookie at all gets a 303 to the login page.
    ///
    /// Never called from [`Client::ensure_input`]; the callers that cannot work
    /// without a live session (`aoc submit`, `aoc run --submit`) ask for it
    /// explicitly.
    ///
    /// A rejected cookie becomes [`WebError::SessionInvalid`] carrying the hint
    /// from [`Session::invalidation_hint`], so the error names the one place the
    /// token came from.
    ///
    /// # Errors
    ///
    /// Returns [`WebError::SessionInvalid`] when the site rejects the cookie,
    /// and [`WebError::Transport`] / [`WebError::Http`] when the check cannot
    /// be made or answers with an unrelated status.
    pub fn check_session(&self) -> Result<(), WebError> {
        let url = format!("{}{SESSION_CHECK_PATH}", self.base_url);
        let response = self
            .get(&url)
            .call()
            .map_err(|err| WebError::Transport(err.to_string()))?;
        classify_session_status(response.status().as_u16(), &url, &self.invalidation_hint())
    }

    /// Prepares the input for a run that will submit: proves the session, throws
    /// the input cache away only when a *different* session filled it, and
    /// returns the cached (or freshly fetched) input path.
    ///
    /// Answers travel back to Advent of Code on this path, so the input has to
    /// belong to the session that will submit them — a swapped cookie means a
    /// different account with different puzzle inputs. The comparison is against
    /// the fingerprint recorded by the previous submit
    /// ([`cache::reconcile_submit_cache`]):
    ///
    /// * nothing recorded yet — the cache was filled by this very session, so
    ///   it is kept and the fingerprint is recorded,
    /// * same fingerprint — unchanged session, cache reused (no refetch),
    /// * different fingerprint — the cached inputs may belong to another
    ///   account: they are cleared and [`Client::ensure_input`] refetches.
    ///
    /// # Errors
    ///
    /// Propagates [`Client::check_session`], [`cache::reconcile_submit_cache`]
    /// and [`Client::ensure_input`].
    pub fn prepare_submit(&self, year: u16, day: u8) -> Result<PathBuf, WebError> {
        check_day(day)?;
        // Fail fast on a dead cookie before touching the cache: a rejected
        // session must not be able to clear a perfectly good cache, and the
        // answer page would report it as an unrecognised response.
        self.check_session()?;
        let session = self.session.as_ref().ok_or(WebError::MissingSession)?;
        cache::reconcile_submit_cache(session)?;
        self.ensure_input(year, day)
    }

    /// Submits `answer` for part `level` (1 or 2) and classifies the response.
    ///
    /// # Errors
    ///
    /// Returns [`WebError::InvalidLevel`] / [`WebError::InvalidDay`] for an
    /// out-of-range part or day, [`WebError::Transport`] when the request never
    /// completes, and [`WebError::Http`] for a status the answer page does not
    /// use.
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
            .post(&url)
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

    /// A `GET` builder with the session cookie attached when the client has one.
    fn get(&self, url: &str) -> RequestBuilder<ureq::typestate::WithoutBody> {
        with_cookie(self.agent.get(url), self.cookie().as_deref())
    }

    /// A `POST` builder with the session cookie attached when the client has one.
    fn post(&self, url: &str) -> RequestBuilder<ureq::typestate::WithBody> {
        with_cookie(self.agent.post(url), self.cookie().as_deref())
    }

    /// The `Cookie` header value, or `None` for an anonymous client.
    fn cookie(&self) -> Option<String> {
        self.session
            .as_ref()
            .map(|session| format!("session={}", session.token()))
    }

    /// The hint naming where the session token was read from, for
    /// [`WebError::SessionInvalid`].
    fn invalidation_hint(&self) -> String {
        self.session
            .as_ref()
            .map_or_else(String::new, Session::invalidation_hint)
    }
}

/// Attaches the session cookie to a request builder, when there is one.
fn with_cookie<B>(builder: RequestBuilder<B>, cookie: Option<&str>) -> RequestBuilder<B> {
    match cookie {
        Some(cookie) => builder.header("Cookie", cookie),
        None => builder,
    }
}

/// Whether the cached description can answer this request without a fetch.
///
/// Only an anonymous client may reuse the cache: with a session in hand the
/// page is the only way to pick up Part Two, so it is fetched again even when a
/// cached Part One exists.
#[must_use]
pub fn should_serve_cached_problem(session_present: bool, cached_present: bool) -> bool {
    !session_present && cached_present
}

/// Validates the 1..=25 day range `AoC` uses.
fn check_day(day: u8) -> Result<(), WebError> {
    if (1..=25).contains(&day) {
        Ok(())
    } else {
        Err(WebError::InvalidDay(day))
    }
}

/// Turns a `/settings` status into a session verdict.
///
/// 200 is the only "logged in" answer. Advent of Code rejects a bad cookie with
/// 500, and a redirect (303) is what you get when the cookie was not accepted at
/// all, so both mean "this cookie does not work" — carrying `hint`, which says
/// where that cookie was read from. Everything else keeps its ordinary meaning:
/// a 429 rate-limit or a 502 from a proxy is not evidence about the cookie and is
/// reported as it is.
fn classify_session_status(status: u16, url: &str, hint: &str) -> Result<(), WebError> {
    match status {
        200 => Ok(()),
        301..=308 | 400 | 401 | 403 | 404 | 500 => Err(WebError::SessionInvalid(hint.to_owned())),
        other => Err(WebError::Http {
            status: other,
            url: url.to_owned(),
        }),
    }
}

/// Reads a response body as UTF-8 text.
fn read_body(mut response: ureq::http::Response<ureq::Body>) -> Result<String, WebError> {
    response
        .body_mut()
        .read_to_string()
        .map_err(|err| WebError::Transport(err.to_string()))
}

/// User-Agent, overridable via `AOC_USER_AGENT`.
#[must_use]
pub fn user_agent() -> String {
    env::var(USER_AGENT_ENV_VAR)
        .ok()
        .map(|ua| ua.trim().to_owned())
        .filter(|ua| !ua.is_empty())
        .unwrap_or_else(|| DEFAULT_USER_AGENT.to_owned())
}

/// Classifies a `/answer` response body by scanning for `AoC`'s marker phrases.
///
/// Order matters: "You don't seem to be solving the right level. Did you
/// already complete it?" contains a completion marker, so the level check runs
/// first.
#[must_use]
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

/// Undoes the handful of HTML entities `AoC` uses inside `<main>`.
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
/// Anything unparseable falls back to a minute, which is `AoC`'s own floor for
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
#[must_use]
pub fn latest_released(today: (u32, u32, u32)) -> (u16, u8) {
    let (year, month, day) = today;
    // A four-digit calendar year always fits, and `min(25)` caps the day at the
    // last puzzle, so both conversions are total once clamped.
    let year_of = |y: u32| u16::try_from(y).unwrap_or(u16::MAX);
    if month == 12 {
        (year_of(year), u8::try_from(day.min(25)).unwrap_or(25))
    } else {
        (year_of(year.saturating_sub(1)), 25)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    /// Stand-in for [`Session::invalidation_hint`] in the status tests.
    const HINT: &str = "overwrite or delete /tmp/xdgtest/aoc/session";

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
        assert_eq!(client.cookie().as_deref(), Some("session=abc123"));
    }

    #[test]
    fn an_anonymous_client_sends_no_cookie() {
        let client = Client::anonymous();
        assert_eq!(client.cookie(), None);
        assert!(client.session().is_none());
    }

    #[test]
    fn the_session_is_visible_when_the_client_has_one() {
        let client = Client::new(Session::new("abc123"));
        assert_eq!(client.session().map(Session::token), Some("abc123"));
    }

    /// The cache split `aoc problem` depends on: only a client without a
    /// session may serve a cached description, because a session is the only way
    /// the page grows Part Two.
    #[test]
    fn only_an_anonymous_client_reuses_a_cached_problem() {
        assert!(should_serve_cached_problem(false, true), "offline hit");
        assert!(!should_serve_cached_problem(false, false), "anonymous miss");
        assert!(
            !should_serve_cached_problem(true, true),
            "session refetches"
        );
        assert!(!should_serve_cached_problem(true, false), "session miss");
    }

    #[test]
    fn problem_requests_reject_impossible_days_before_any_request() {
        let client = Client::anonymous();
        assert!(matches!(
            client.fetch_problem(2024, 0),
            Err(WebError::InvalidDay(0))
        ));
        assert!(matches!(
            client.ensure_problem(2024, 26),
            Err(WebError::InvalidDay(26))
        ));
    }

    #[test]
    fn the_session_probe_targets_the_light_settings_page() {
        // Not an input download: `aoc submit` may call this on every run.
        assert_eq!(SESSION_CHECK_PATH, "/settings");
    }

    #[test]
    fn a_working_cookie_is_a_200() {
        assert!(classify_session_status(200, "https://example/settings", HINT).is_ok());
    }

    /// `AoC` answers 500 for a bogus/expired cookie and 303 (to the login page)
    /// when the cookie was not accepted at all; both mean "does not work".
    #[rstest]
    #[case(303)]
    #[case(400)]
    #[case(401)]
    #[case(403)]
    #[case(404)]
    #[case(500)]
    fn a_rejected_cookie_is_session_invalid(#[case] status: u16) {
        let err = classify_session_status(status, "https://example/settings", HINT).unwrap_err();
        assert!(
            matches!(&err, WebError::SessionInvalid(hint) if hint == HINT),
            "got {err:?}"
        );
        assert_eq!(
            err.to_string(),
            format!("this session cookie does not work (invalid or expired) — {HINT}")
        );
    }

    #[test]
    fn a_rejected_cookie_names_the_session_file_it_came_from() {
        // End to end from the session: the hint travels into the error.
        let session = Session::with_source(
            "bogus",
            crate::session::Source::File(PathBuf::from("/tmp/xdgtest/aoc/session")),
        );
        let err = classify_session_status(
            500,
            "https://example/settings",
            &session.invalidation_hint(),
        )
        .unwrap_err();
        assert!(
            err.to_string()
                .contains("overwrite or delete /tmp/xdgtest/aoc/session"),
            "got {err}"
        );
    }

    #[test]
    fn statuses_that_say_nothing_about_the_cookie_stay_http_errors() {
        for status in [429, 502, 503] {
            let err =
                classify_session_status(status, "https://example/settings", HINT).unwrap_err();
            assert!(
                matches!(err, WebError::Http { status: got, .. } if got == status),
                "got {err:?}"
            );
        }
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
