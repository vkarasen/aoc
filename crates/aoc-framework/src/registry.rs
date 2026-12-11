use std::io::BufRead;

use crate::{
    error::AocError,
    prelude::{Answer, Solution},
    viz::Visualize,
};

/// A solved day: part A's answer, plus part B's when it is implemented.
pub type Solved = (Answer, Option<Answer>);

/// The signature every registered day is reduced to. A named alias keeps the
/// table's field legible and keeps `clippy::type_complexity` quiet.
pub type SolveFn = fn(&mut dyn BufRead) -> Result<Solved, AocError>;

/// One registered day: how to solve it from a raw puzzle input.
///
/// The whole day is described by a single function pointer rather than the
/// separate `part_a`/`part_b` pointers of the `FromStr` era, because parsing is
/// now part of solving and must happen exactly once. Keeping it a plain function
/// pointer (not a trait object) is what lets the table stay `const`
/// constructible for `linkme`.
pub struct DayEntry {
    pub year: u16,
    pub day: u8,
    pub solve: SolveFn,
}

#[linkme::distributed_slice]
pub static DAYS: [DayEntry];

/// A day that can be driven interactively by `aoc run --tui`.
///
/// `new` builds the visualizer from the day's raw input file contents, mirroring
/// how [`DayEntry`] holds plain function pointers so the table stays `const`
/// constructible for `linkme`. Key handling needs no extra registration: it is
/// opt-in per visualizer via [`Visualize::on_key`].
pub struct VisualizerEntry {
    pub year: u16,
    pub day: u8,
    pub new: fn(&str) -> Result<Box<dyn Visualize>, AocError>,
}

#[linkme::distributed_slice]
pub static VISUALIZERS: [VisualizerEntry];

/// Parses `input` into `D` once, then solves both parts on two threads.
///
/// Part B is computed even when part A fails: the scope's second thread runs
/// regardless of part A's result, so a part-A error is still reported first
/// without leaving a half-finished solve behind. A part B error only surfaces
/// once part A succeeded, and `None` (not implemented) survives as `None`.
/// Panics are resumed on the calling thread, so a panicking part reads the same
/// as one that panicked inline.
///
/// # Errors
///
/// Returns [`AocError`] when the input does not parse as `D`, when reading it
/// fails, or when either part fails.
pub fn solve<D: Solution + Sync>(input: &mut dyn BufRead) -> Result<Solved, AocError> {
    let day = D::parse(input)?;
    let (a, b) = std::thread::scope(|scope| {
        let part_b = scope.spawn(|| day.part_b());
        let a = day.part_a();
        let b = part_b
            .join()
            .unwrap_or_else(|panic| std::panic::resume_unwind(panic));
        (a, b)
    });
    Ok((a?, b.transpose()?))
}

#[macro_export]
macro_rules! register {
    ($year:expr, $day:expr, $ty:ty) => {
        #[allow(dead_code)]
        #[::linkme::distributed_slice($crate::registry::DAYS)]
        static _REGISTER: $crate::registry::DayEntry = $crate::registry::DayEntry {
            year: $year,
            day: $day,
            solve: $crate::registry::solve::<$ty>,
        };
    };
}

/// Register a day's TUI visualizer. The referenced function must have the
/// signature `fn(&str) -> Result<Box<dyn Visualize>, AocError>`.
#[macro_export]
macro_rules! register_visualize {
    ($year:expr, $day:expr, $f:path) => {
        #[allow(dead_code)]
        #[::linkme::distributed_slice($crate::registry::VISUALIZERS)]
        static _REGISTER_VIZ: $crate::registry::VisualizerEntry =
            $crate::registry::VisualizerEntry {
                year: $year,
                day: $day,
                new: $f,
            };
    };
}
