//! Generates `$OUT_DIR/days.rs` with the module tree for every `yearNNNN/dayNN`
//! directory under `src/`. Keeping this generated means adding a day via
//! `setup_day` needs no hand-editing of `lib.rs`.

use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    let manifest_dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let src = manifest_dir.join("src");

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
        let mut days: Vec<String> = Vec::new();
        for entry in read_dir(&yeardir) {
            let name = entry_name(&entry);
            if entry.is_dir() && is_day(&name) {
                days.push(name);
            }
        }
        // Day directories are zero-padded, so lexicographic order is day order.
        days.sort();

        out.push_str(&format!("pub mod {year} {{\n"));
        for day in &days {
            // `include!` resolves paths relative to OUT_DIR, so point each
            // module at its real source file explicitly.
            let path = src.join(year).join(day).join("mod.rs");
            out.push_str(&format!("    #[path = {:?}]\n    pub mod {day};\n", path));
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
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn is_year(name: &str) -> bool {
    name.len() == 8 && name.starts_with("year") && name[4..].chars().all(|c| c.is_ascii_digit())
}

fn is_day(name: &str) -> bool {
    name.len() == 5 && name.starts_with("day") && name[3..].chars().all(|c| c.is_ascii_digit())
}
