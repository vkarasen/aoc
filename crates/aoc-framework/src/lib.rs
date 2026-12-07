//! The puzzle-agnostic framework every day is written against.
//!
//! Five pieces, deliberately independent of each other's internals:
//!
//! - [`answer`] — [`Answer`](answer::Answer), a number in all but a handful of
//!   days, where the puzzle wants text.
//! - [`prelude`] — the tier traits [`Parse`](prelude::Parse) and
//!   [`Solution`](prelude::Solution), the [`Answer`](answer::Answer) re-export
//!   and the [`reader`](prelude::reader) helper used by example fixtures.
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

pub mod answer;
pub mod error;
pub mod prelude;
pub mod registry;
pub mod viz;
