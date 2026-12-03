# Advent of Code — Rust

Solutions to [Advent of Code](https://adventofcode.com/), organised as a
five-crate Rust workspace behind one `aoc` binary: run registered solutions,
fetch and cache puzzle inputs, fetch puzzle descriptions, and submit answers.

```sh
nix develop     # devshell: pinned toolchain, nextest/deny/audit, `setup_day`
aoc run         # newest registered solution; input is fetched on first use
aoc --help      # run / fetch / problem / submit / view-input
```

`aoc` is on `PATH` in the devshell once a debug build exists
(`CARGO_TARGET_DIR` is `.envrc`-bound and its `debug/` is prepended); otherwise
use `nix run . -- <args>` or `cargo run -- <args>`.

Adding a day is a directory plus one `register!` line — the module tree,
registry and CLI pick it up automatically.

## Getting started

**What Advent of Code is.** A daily programming puzzle released through
December — see [adventofcode.com](https://adventofcode.com/) for the story and
the full rules. What matters for this repo: every puzzle has **two parts**, and
every account gets a **unique input**, so answers differ from person to person;
you progress by submitting answers on the website, which replies only
*correct* / *too high* / *too low*.

**nix is the entryway.** `nix develop` gives you the pinned Rust toolchain, the
`aoc` binary (after one debug build) and the check tooling (`nix flake check`,
`cargo nextest run`, clippy, deny, audit). With `direnv` installed the devshell
loads automatically on `cd`. Nothing here is meant to be built outside nix.

**The CLI, by task.**

- `aoc problem <day>` — fetch and cache the puzzle description as Markdown.
- `aoc fetch <day>` / `aoc view-input <day>` — download / page the input.
- `aoc run <day>` — run the registered solution; add `--tui` to visualize.
- `aoc submit <day> --part a --answer <VALUE>` — submit directly;
  `aoc run --submit` submits whatever the solution computed (skipping parts
  already recorded as correct for this input).
- `nix run .#setup-day -- <day> --year <year>` — scaffold a fresh day from
  the template, then add one `register!` line to its `mod.rs`.

`<day>` and `--year` are optional; omitted, they mean the newest registered day
and year.

**Session cookie (needed to fetch inputs and submit).** Puzzles are per-account,
so adventofcode.com has to know who is asking:

1. Log in at <https://adventofcode.com/> (OAuth via GitHub, Google, Reddit,
   Twitter or a password).
2. Open dev tools → *Application* / *Storage* → *Cookies* →
   `adventofcode.com` → the `session` row, and copy its hex value.
3. Either `export AOC_SESSION=<hex>` in your shell, or write the hex to
   `~/.config/aoc/session` as the first line. The env var wins when both are
   set. The token is never written anywhere else — only its hash is stored.

Inputs and descriptions are cached under `$XDG_CACHE_HOME/aoc/`, so fetching is
a one-time cost per day.

**On the `barebones` branch** ([below](#this-repo-vs-the-barebones)) there are no
solutions: same commands, but `aoc run` reports `no solution registered` until
you scaffold a day and add its `register!` line.

**Contributing? Read [AGENTS.md](AGENTS.md)** for the crate layout, the
solution/registry model, conventions, CLI reference, and the quality gates.

## This repo vs. the barebones

This repository is one person's personal set of solutions: the day modules under
`crates/aoc-solutions/src/year*/day*/` are *the answers*, and they are not meant
as worked examples to copy. What *is* reusable is the scaffolding around them —
`aoc-framework` (the `Parse`/`Solution`/`Visualize` traits and the `linkme`
registry), the `aoc` CLI with its adventofcode.com client, the `gen-days` /
`setup-day` tooling, and the `aoc-tutor` skill — with the solutions stripped out.
That barebones tree lives on the `barebones` branch and can be generated with
`nix run .#gen-barebones`.

License: MIT — see [LICENSE](LICENSE).
