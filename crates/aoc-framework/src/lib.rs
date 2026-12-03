//! The puzzle-agnostic framework every day is written against.
//!
//! Four pieces, deliberately independent of each other's internals:
//!
//! - [`prelude`] — the tier traits [`Parse`](prelude::Parse) and
//!   [`Solution`](prelude::Solution), the [`Answer`](prelude::Answer) alias and
//!   the [`reader`](prelude::reader) helper used by example fixtures.
//! - [`registry`] — the [`linkme`] distributed slices ([`DAYS`](registry::DAYS)
//!   and [`VISUALIZERS`](registry::VISUALIZERS)) plus the
//!   [`register!`](crate::register) macros that fill them.
//! - [`error`] — [`AocError`](error::AocError), the single error type days,
//!   the registry and the binary all speak.
//! - [`viz`] — the [`Visualize`](viz::Visualize) stepper trait behind
//!   `aoc run --tui`.
//!
//! Nothing here knows about puzzle types: no `aoc-core`, no algorithm crates.
//! Helper crates' errors reach [`AocError`](error::AocError) through its
//! `Other` variant, so the framework never grows a variant per helper.

pub mod error;
pub mod prelude;
pub mod registry;
pub mod viz;
