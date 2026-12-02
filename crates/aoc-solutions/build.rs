//! Generates `$OUT_DIR/days.rs` with the module tree for every `yearNNNN/dayNN`
//! directory under `src/`. Keeping this generated means adding a day via
//! `setup_day` needs no hand-editing of `lib.rs`.

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    let manifest_dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let src = manifest_dir.join("src");

    // Relative paths in rerun-if-changed are manifest-relative, and watching the
    // directory catches a brand-new `yearNNNN/` outright.
    println!("cargo:rerun-if-changed=src");

    let mut years: Vec<String> = Vec::new();
    for entry in read_dir(&src) {
        let name = entry_name(&entry);
        if entry.is_dir() && is_year(&name) {
            years.push(name);
        }
    }
    years.sort();

    let mut out = String::new();
    for year in &years {
        let yeardir = src.join(year);
        // A new `dayNN/` directory inside an existing year must re-run this
        // script, so each scanned year directory is watched explicitly.
        println!("cargo:rerun-if-changed={}", yeardir.display());
        let mut days: Vec<String> = Vec::new();
        for entry in read_dir(&yeardir) {
            let name = entry_name(&entry);
            if entry.is_dir() && is_day(&name) {
                days.push(name);
            }
        }
        // Day directories are zero-padded, so lexicographic order is day order.
        days.sort();

        // Writing to a `String` cannot fail, so the `Result` is discarded.
        let _ = writeln!(out, "pub mod {year} {{");
        for day in &days {
            // `include!` resolves paths relative to OUT_DIR, so point each
            // module at its real source file explicitly. The path is emitted as
            // a Rust string literal, so `"` and `\` are escaped by hand rather
            // than relying on `Debug` formatting.
            let path = src.join(year).join(day).join("mod.rs");
            let path = path
                .display()
                .to_string()
                .replace('\\', "\\\\")
                .replace('"', "\\\"");
            let _ = writeln!(out, "    #[path = \"{path}\"]\n    pub mod {day};");
        }
        out.push_str("}\n");
    }

    let out_dir = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    fs::write(out_dir.join("days.rs"), out).unwrap();
}

fn read_dir(dir: &Path) -> Vec<PathBuf> {
    match fs::read_dir(dir) {
        Ok(entries) => entries.map(|e| e.unwrap().path()).collect(),
        Err(_) => Vec::new(),
    }
}

fn entry_name(entry: &Path) -> String {
    entry
        .file_name()
        .map_or_default(|n| n.to_string_lossy().into_owned())
}

fn is_year(name: &str) -> bool {
    name.len() == 8 && name.starts_with("year") && name[4..].chars().all(|c| c.is_ascii_digit())
}

fn is_day(name: &str) -> bool {
    name.len() == 5 && name.starts_with("day") && name[3..].chars().all(|c| c.is_ascii_digit())
}
