# Advent of Code — Rust

Solutions to [Advent of Code](https://adventofcode.com/), organised as a
four-crate Rust workspace behind one `aoc` binary: run registered solutions,
fetch and cache puzzle inputs, fetch puzzle descriptions, and submit answers.

```sh
nix develop     # devshell: pinned toolchain, nextest/deny/audit, `setup_day`
aoc run         # newest registered solution; input is fetched on first use
aoc --help      # run / fetch / problem / submit / view-input
```

`aoc` is on `PATH` in the devshell once a debug build exists
(`CARGO_TARGET_DIR` is `.envrc`-bound and its `debug/` is prepended); otherwise
use `nix run . -- <args>` or `cargo run -- <args>`.

Needs an adventofcode.com session cookie: export `AOC_SESSION`, or write the
cookie to `~/.config/aoc/session`. Inputs are cached under
`$XDG_CACHE_HOME/aoc/`.

Adding a day is a directory plus one `register!` line — the module tree,
registry and CLI pick it up automatically.

**Contributing? Read [AGENTS.md](AGENTS.md)** for the crate layout, the
solution/registry model, conventions, CLI reference, and the quality gates.

License: MIT — see [LICENSE](LICENSE).
