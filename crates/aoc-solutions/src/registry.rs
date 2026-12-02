use crate::{
    error::AocError,
    prelude::{Answer, Solution},
    viz::Visualize,
};

pub struct DayEntry {
    pub year: u16,
    pub day: u8,
    pub part_a: fn(&str) -> Result<Answer, AocError>,
    pub part_b: fn(&str) -> Option<Result<Answer, AocError>>,
}

#[linkme::distributed_slice]
pub static DAYS: [DayEntry];

/// A day that can be driven interactively by `aoc run --tui`.
///
/// `new` builds the visualizer from the day's raw input file contents, mirroring
/// how [`DayEntry`] holds plain function pointers so the table stays `const`
/// constructible for `linkme`.
pub struct VisualizerEntry {
    pub year: u16,
    pub day: u8,
    pub new: fn(&str) -> Result<Box<dyn Visualize>, AocError>,
}

#[linkme::distributed_slice]
pub static VISUALIZERS: [VisualizerEntry];

/// Wraps a [`std::str::FromStr`] implementation as a registered day's `part_a`.
///
/// # Errors
///
/// Returns [`AocError`] when the input does not parse as `D`, and passes on
/// whatever `D::part_a` returns.
pub fn part_a<D: Solution>(input: &str) -> Result<Answer, AocError> {
    D::from_str(input)?.part_a()
}

#[must_use]
pub fn part_b<D: Solution>(input: &str) -> Option<Result<Answer, AocError>> {
    match D::from_str(input) {
        Ok(d) => d.part_b(),
        Err(e) => Some(Err(e)),
    }
}

#[macro_export]
macro_rules! register {
    ($year:expr, $day:expr, $ty:ty) => {
        #[allow(dead_code)]
        #[::linkme::distributed_slice($crate::registry::DAYS)]
        static _REGISTER: $crate::registry::DayEntry = $crate::registry::DayEntry {
            year: $year,
            day: $day,
            part_a: $crate::registry::part_a::<$ty>,
            part_b: $crate::registry::part_b::<$ty>,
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
