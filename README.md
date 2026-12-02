# Advent of Code — Rust

Solutions to [Advent of Code](https://adventofcode.com/), written in Rust.
Today the repo covers **AoC 2024** and builds a single binary, `aoc_24`, which
runs one selected day against a puzzle input file.

## Getting started

Everything goes through the Nix flake; there is no separate Rust install step.

```sh
nix develop      # or: direnv allow (the .envrc calls `use flake`)
```

The devshell pins the **latest stable** Rust toolchain (currently 1.100.1, via
`rust-toolchain.toml`) plus `rustfmt`/`clippy`, so the same toolchain is used
locally and in CI-style checks.

Common commands:

```sh
nix build                       # build the `aoc_24` binary
nix run . -- day1               # run a single day (input file must already exist)
nix flake check                 # run all flake checks (fmt, clippy, doc, nextest, audit, deny)
```

The binary takes a day (`day1` … `day16`, `day24`) and reads
`input/day<N>.txt` by default; use `-i/--input <path>` to point at another file
or directory. Inputs are never committed — download them first (see below).

Tests:

```sh
cargo test                      # plain cargo
cargo nextest run               # nextest runner
cargo xtest                     # nextest alias from .cargo/config.toml
```

## Setting up a new day

```sh
setup_day [--year <year>] <Day>
```

`setup_day` (available inside the devshell) defaults to year 2024 and:

- creates `src/day<N>/mod.rs` from `templates/mod.rs` and `git add`s it, then
- downloads that day's puzzle input to `input/day<N>.txt` using
  [aoc-cli](https://github.com/scarvalhojr/aoc-cli) — see that project's README
  for session-cookie setup.

Pass `--year 2025 <Day>` to pull from a different season. Afterwards, wire the
new module up in `src/main.rs` (module declaration + `Days` variant + dispatch
arm).

## Development tooling

The devshell provides:

| Tool | Purpose |
| --- | --- |
| `cargo-nextest` | test runner (`cargo nextest run`, `cargo xtest`) |
| `cargo-deny` | license / advisory / duplicate / source policy (`cargo deny check`) |
| `cargo-audit` | RUSTSEC advisory scan |
| `alejandra` | Nix formatter (`nix fmt`) |

`rustfmt` config lives in `rustfmt.toml`, clippy config in `clippy.toml`, the
dependency policy in `deny.toml`, and nextest settings in `.config/nextest.toml`.

The build is **native-only** (`x86_64-linux`): `ndarray-linalg` is used with the
`netlib-system` feature and links against the system LAPACK/BLAS plus gfortran,
both supplied by the flake.

## Direction (planned, not implemented yet)

This repo is intended to run for multiple years, which means growing from "one
binary with one module per day" into something more structured. The plan:

- **Multiple AoC years in one repo** — year is a first-class selector, not
  implied by the crate name.
- **Each day as its own module/library directory** — implementation plus its
  own tests colocated, so a day can be built, tested and reviewed in isolation.
- **A central binary entry point** — one runner that selects year + day and
  drives run/submit, instead of the per-day `match` arm in `src/main.rs`.
- **Shared generic libraries** for recurring problem shapes (grids/tables,
  graphs, pathfinding, parsing helpers, …) built up across years.

None of this restructuring has happened yet: `src/` is still the flat
`day<N>/mod.rs` layout described above, with `src/graph/` and `src/table/` as
the first shared helper modules.

## License

MIT — see [LICENSE](LICENSE).
