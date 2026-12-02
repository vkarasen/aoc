//! HTTP client for adventofcode.com: session auth, input fetching + caching, and
//! answer submission.
//!
//! Deliberately CLI-free: `crates/aoc` wires this up in a later pass.
//!
//! ```no_run
//! use aoc_web::Client;
//!
//! # fn main() -> Result<(), aoc_web::WebError> {
//! let client = Client::from_env()?;
//! let path = client.ensure_input(2024, 1)?;
//! println!("input cached at {}", path.display());
//! # Ok(())
//! # }
//! ```

pub mod cache;
pub mod client;
pub mod error;
pub mod session;

pub use client::{latest_released, parse_submit_outcome, user_agent, Client, SubmitOutcome};
pub use error::WebError;
pub use session::Session;
