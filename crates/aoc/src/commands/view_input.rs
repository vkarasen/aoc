//! `aoc view-input`: open a day's puzzle input in the pager.

use miette::{IntoDiagnostic, Result, WrapErr};

use crate::cli::ViewInputArgs;
use crate::input::cached_input_path;
use crate::resolve::{resolve_released_target, today};

pub(crate) fn view_input(args: &ViewInputArgs) -> Result<()> {
    let (year, day) = resolve_released_target(args.year, args.day, today());
    let path = cached_input_path(year, day)?;

    let pager = pager();
    let status = std::process::Command::new(&pager)
        .arg(&path)
        .status()
        .into_diagnostic()
        .with_context(|| format!("failed to start the pager '{pager}'"))?;

    if !status.success() {
        miette::bail!("the pager '{pager}' exited with {status}");
    }
    Ok(())
}

/// The pager to open inputs with: `$PAGER` when set and non-empty, else `less`.
fn pager() -> String {
    match std::env::var("PAGER") {
        Ok(pager) if !pager.trim().is_empty() => pager,
        _ => "less".to_owned(),
    }
}
