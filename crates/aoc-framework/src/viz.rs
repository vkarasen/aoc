//! The visualization contract used by `aoc run --tui`.
//!
//! A [`Visualize`] is a stepper: the binary owns the terminal, the event loop and
//! the frame timing, while a day only has to know how to paint its current state
//! and how to move to the next one. Keeping the trait this small also keeps it
//! object safe, so days can hand back a `Box<dyn Visualize>` from a plain
//! `fn(&str)` pointer in the [`VISUALIZERS`](crate::registry::VISUALIZERS)
//! registry — the same shape as the `DAYS` registry.
//!
//! Nothing here (nor anywhere else in the library) may depend on `anyhow`: the
//! library speaks [`AocError`](crate::error::AocError), the binary translates.

use ratatui::Frame;

pub trait Visualize {
    /// Paint the current state into the whole terminal area.
    fn draw(&self, frame: &mut Frame<'_>);

    /// Advance one step. Returns `false` once there is nothing left to show,
    /// which lets the driver auto-pause playback.
    fn advance(&mut self) -> bool;
}
