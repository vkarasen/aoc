# AGENTS.md

Orientation for a fresh agent. Read this before touching code; it replaces
rediscovery of the layout, the registry mechanism, the conventions, and the
gates.

## Overview

Advent of Code solutions in Rust. One binary (`aoc`) that runs registered
solutions, fetches/caches puzzle inputs and descriptions, and submits answers.
Multi-year by design: a season is a `year<YYYY>/` directory, not a crate.

Entry points: `nix develop`, then `aoc run`, `aoc --help`. The devshell prepends
`$CARGO_TARGET_DIR/debug` to `PATH` (`CARGO_TARGET_DIR` is bound in `.envrc`,
default `$XDG_CACHE_HOME/aoc/target`), so `aoc` exists after a debug `cargo
build`; otherwise `nix run . -- <args>` / `cargo run -- <args>`.

## Crate layout

Four crates, split by dependency weight. `[workspace.dependencies]` in the root
`Cargo.toml` is the single source of truth for versions; every crate pulls
`{ workspace = true }`. `[workspace.lints.clippy]` sets `all` + `pedantic` to
`warn` — every crate opts in with `[lints] workspace = true`.

| Crate | Artifact | Contents |
| --- | --- | --- |
| `crates/aoc-core` | `aoc_core` (lib) | Problem-agnostic helpers: `table` (`CharTable = Array2<char>`, borrowed `PPCharTable`, `TableIdx`/`TableDir` = `vek` `Vec2<usize>`/`Vec2<isize>`, `parse_char_table`, `cast_ray`), `graph` (`NodeMap = BiMap<NodeIndex, TableIdx>`, `get_node_or_insert`), `parse` (`parse_usize`, `parse_isize` on `nom`), `CoreError`. No AoC-specific types. |
| `crates/aoc-solutions` | `aoc_solutions` (lib) | The solution library: `prelude` (`Answer`, `AocError`, `Solution`), `viz` (`Visualize`), `registry` (`linkme` slices + `register!`/`register_visualize!`), `error` (`AocError`), `year<YYYY>/day<NN>/` modules, and `build.rs`. Algorithm deps live here (`ndarray`, `ndarray-linalg`, `lasso`, `itertools`, `rayon`, `petgraph`, `nom`, `vek`, `bimap`, `ratatui`, `thiserror`). |
| `crates/aoc-web` | `aoc_web` (lib) | adventofcode.com client, CLI-free: `Session`, XDG `cache`, `Client` (fetch input/problem, `prepare_submit`, `submit`, `check_session`), `problem` (HTML → Markdown via `htmd`), `submissions` store + input `fingerprint` (md5). Deps: `ureq`, `directories`, `md-5`, `sha2`, `htmd`, `thiserror`. |
| `crates/aoc` | `aoc` (bin only) | clap surface (`cli`, `commands/{run,fetch,problem,submit,view_input}`), plus `input`, `resolve`, `session`, `tui`. Depends on `aoc-solutions` + `aoc-web` only — zero algorithm or HTTP deps of its own. |

Rules that hold across the workspace:

- Libraries speak `AocError` / `WebError` (`thiserror`). No `anyhow` dependency
  exists anywhere in the workspace; `miette` appears only in the binary
  (`main.rs` renders `{report:?}`).
- `aoc-core` knows nothing about puzzle types; if it needs `AocError`, the code
  belongs in `aoc-solutions`.
- `aoc` does not depend on `aoc-core` directly — reusable prelude items come
  through `aoc_solutions::prelude` (which re-exports `parse_usize`/`parse_isize`).

## Solution & Visualize model

```rust
pub type Answer = usize;
pub trait Solution: std::str::FromStr<Err = AocError> {
    fn part_a(&self) -> Result<Answer, AocError>;      // required
    fn part_b(&self) -> Option<Result<Answer, AocError>>; // None = not implemented
}
```

Three tiers, deliberately independent:

1. **Every day** implements `FromStr<Err = AocError>` — the parse-once rule made
   structural. The input string is parsed exactly once, in `FromStr`, into the
   `Day` model.
2. **Days with a solved part A** implement `Solution`, which in practice only
   forwards to inherent `part_a`/`part_b` methods so tests and part B can call
   those without importing the trait.
3. **`Visualize`** is a separate trait with no supertrait —

```rust
pub trait Visualize {
    fn draw(&self, frame: &mut ratatui::Frame<'_>);
    fn advance(&mut self) -> bool; // false = out of steps, auto-pause
}
```

— and its registered constructor is a plain `fn(&str) -> Result<Box<dyn
Visualize>, AocError>`. So a parse-only day (no `Solution`) can still be
visualized; the constructor parses whatever it needs itself.

The binary owns the terminal, event loop, and frame timing; a day only paints
and steps. A day with `part_b() == None` prints `part b: not implemented yet`
(and `aoc run --part b` exits non-zero).

`templates/mod.rs` is the heavily commented canonical day shape: model,
inherent part methods, `Solution` forwarding, `rstest` example/parse fixtures,
stubbed part tests, and a commented-out `Visualize` block.

## Registry & adding a day

`crates/aoc-solutions/src/registry.rs` holds two `linkme` distributed slices:

```rust
pub static DAYS: [DayEntry];               // {year, day, part_a, part_b}
pub static VISUALIZERS: [VisualizerEntry]; // {year, day, new}
```

The fn-pointer fields are `fn(&str) -> Result<Answer, AocError>`,
`fn(&str) -> Option<Result<Answer, AocError>>` and
`fn(&str) -> Result<Box<dyn Visualize>, AocError>`.

Plain function pointers (not trait objects) so the tables stay const
constructible. Registration is two macros:

```rust
crate::register!(2024, 24, Day);
crate::register_visualize!(2024, 11, visualize);
```

`crates/aoc-solutions/build.rs` scans `src/year*/day*/` and emits
`$OUT_DIR/days.rs` (`pub mod year2024 { pub mod day01; … }`), which `lib.rs`
`include!`s. Consequences:

- **Adding a day = a `year<YYYY>/day<NN>/` directory + one `register!` line.**
  No module list, no `match` arm, no `lib.rs` edit.
- Day modules stay `pub` (the generated tree is public; `yearY::dayN` paths are
  a supported reuse channel).
- Scaffold with `setup_day <day>` / `setup_day --year 2025 <day>`: it copies
  `templates/mod.rs`, substitutes `YEAR`/`DAY`, and `git add`s the file. It does
  **not** download the input (the CLI fetches on first use) and only accepts
  days 1–24, defaulting to year 2024.

Resolution order (`crates/aoc/src/resolve.rs`):

- `run` / `--tui`: newest **registered** solution — max year, then max day; if
  `--year` is given without a day, the max day of that year.
- `fetch` / `problem` / `submit` / `view-input`: newest **released** puzzle per
  Advent of Code's calendar in **local time** (UTC fallback), independent of
  what is implemented here.

The registry entry is looked up before the input is resolved, so asking for an
unimplemented day fails without touching the network.

## Conventions

- **Parse once.** `FromStr` is the only place the input string is turned into a
  model; part B never re-parses, tests parse the example fixture once too.
- **Part B is a new function over the parsed model.** Pick a reuse shape before
  writing part A: `new-algorithm` (only the model is shared), `flag-knob` (one
  algorithm parameterised), `projection` (heavy work hoisted into `FromStr`,
  parts are thin aggregations), `transform-rerun` (same solver over a
  transformed model), `run-longer` (one algorithm, bigger N), `oracle-search`
  (part A's routine over a generated candidate space). There is deliberately no
  re-parse case.
- **Promotion threshold:** code moves into `aoc-core` only when shared by 3+ days
  or clearly generic. Narrower cross-day reuse is imported directly via
  `crate::yearY::dayN::…` rather than being generalised early.
- **Errors:** `AocError::Parse(String)` for parse failures, `AocError::Core`
  from `aoc_core::CoreError`, `AocError::Other(Box<dyn Error + Send + Sync>)`
  for the rest.
- **notes.md:** each *new* day ships a `notes.md` next to its `mod.rs` with
  greppable sections: `Problem` / `Technique` / `Shape` / `Crates` /
  `Similar-to`. Written by the tutor after solving. (No day has one yet; the
  existing year2024 days predate the convention.)
- Tests live in the day's `mod.rs` (`rstest` fixtures: raw example + expected
  parsed model, then part assertions); helper crates test themselves.
- Doc comments are behavioural (`# Errors` sections included) because `cargo doc`
  runs with `--deny warnings` and clippy is pedantic.

## CLI reference

`aoc` is clap-derive; `aoc --help` / `aoc <cmd> --help` are authoritative.
`DAY` and `--year` are always optional (see resolution order above).

| Command | Flags | Notes |
| --- | --- | --- |
| `aoc run [DAY]` | `--year`, `--part a\|b`, `-i/--input PATH`, `--tui`, `--submit` | Prints `part a: <answer>` / `part b: <answer>`, each followed by a `✓` badge when the submissions store says that input's answer is confirmed. `-i` takes a file or a directory holding `dayNN.txt`. `--submit` runs both parts in order (part B gated on part A being correct) and never resubmits parts already recorded for this input; `--tui` conflicts with `--submit`. |
| `aoc fetch [DAY]` | `--year` | Downloads into the cache, prints the path and `(downloaded …)`/`(already cached)`. |
| `aoc problem [DAY]` | `--year` | Fetches the description, converts it to Markdown, caches it. Part One works **without** a session; Part Two is included once the session has answered Part One. |
| `aoc submit [DAY]` | `--year`, `--part a\|b` (required), `--answer <VALUE>` (required) | Forcing path — bypasses the local already-solved check. |
| `aoc view-input [DAY]` | `--year` | Pager: `$PAGER` if set and non-empty, else `less`. Fetches first on a miss. |
| `aoc completions <shell>` | — | Hidden from `--help`; the devshell shellHook sources it. |

Submit output glyphs: `✓` accepted / already solved, `✗` rejected (too high, too
low, wrong, wrong level, rate limited, unrecognised), `⏳` too soon.

## Session & cache

- **Cookie:** `AOC_SESSION` (non-empty wins), else the first line of
  `~/.config/aoc/session` (XDG-aware via `directories`). The token is never
  written to disk — only its sha256 fingerprint.
- **Inputs:** `$XDG_CACHE_HOME/aoc/inputs/{year}/day{NN}.txt`.
- **Problems:** `$XDG_CACHE_HOME/aoc/problems/{year}/day{NN}.md`.
- **State:** `$XDG_STATE_HOME/aoc/` — the `submissions` store and
  `session-fingerprint`. The submissions store is keyed on the input's md5
  fingerprint plus (year, day, part); it drives both `--submit`'s skip logic and
  the `✓` badge. A session swap clears cached inputs at submit time (inputs
  belong to the account that downloaded them); the token is only compared by
  hash, never stored.

## Gates

All of these must pass before a change is done:

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- --deny warnings  # pedantic is ON
cargo fmt --all -- --check                        # rustfmt.toml: width 100
nix flake check   # build, fmt, clippy, doc, doctest, nextest, audit, deny
cargo deny check  # bans/licenses/sources (deny.toml); advisories via audit
cargo audit       # RUSTSEC, from the pinned advisory-db flake input
```

`cargo nextest run` / `cargo xtest` (alias in `.cargo/config.toml`) runs the
suite; `.config/nextest.toml` sets `fail-fast = false`, 60s slow timeout. nextest
does **not** run doctests — that is the separate `doctest` check.

## Nix & build

- `flake.nix` is `flake-parts` + `import-tree ./nix`; modules are
  `nix/{_lib,apps,checks,devshell,packages,setup-day,systems}.nix`.
- Build via `crane`; toolchain via `fenix` `fromToolchainFile`
  (`rust-toolchain.toml`: stable + rustfmt/clippy/rust-src).
- **Native-only `x86_64-linux`.** `ndarray-linalg` with `netlib-system` links
  system LAPACK/BLAS + gfortran, supplied by the flake.
- `packages.default` = the release `aoc` binary (`doCheck = false`);
  `packages.setup-day` = the `setup_day` shell app; `devShells.default` adds
  `cargo-nextest`, `cargo-deny`, `cargo-audit`, `setup_day`, the LAPACK inputs,
  and the `aoc` debug path + completions shellHook.
- `nix fmt` = `alejandra`. `nix flake check` runs `nix/checks.nix`; advisories
  are checked by `audit`, not `deny` (no network in the sandbox).
- `nix/_lib.nix` pins a `sha256` for the upstream `channel-rust-stable.toml`
  manifest; every new stable Rust release requires refreshing it
  (`nix store prefetch-file --json <url> | jq -r .hash`). `nix/systems.nix`
  declares `x86_64-linux` — without it every `perSystem` evaluates to nothing
  and `nix flake check` passes vacuously.
- Dependency versions are bumped only in `[workspace.dependencies]`; a crate
  rename only needs `[workspace.metadata.package].name` changed (the Nix side
  reads `pname`/`mainProgram` from it).

## Known liabilities

- **`ndarray 0.15.6` + `ndarray-linalg 0.16.0` (`netlib-system`) are pinned for
  year2024 day13's linear algebra.** They pull LAPACK/BLAS + gfortran build
  inputs and are the reason the build is native-only. Do **not** bump either
  without rewriting day13 off `ndarray_linalg::Solve`.
- `aoc-solutions` therefore carries both `ndarray` and `ndarray-linalg`; any
  other crate needing matrices should reuse `aoc-core`'s `CharTable` instead of
  adding a new array stack.
- The registry tables are `linkme` distributed slices: entries only exist if
  their module is compiled in, so a day missing from `DAYS` is almost always a
  forgotten `register!` line or a directory name that does not match
  `y{4} digits`/`day{2} digits`.

## Off-limits: the 2024 solutions are pre-rework

The `year2024` solutions (days 1–16 and 24) predate the current architecture and
were written before this layout, template and conventions existed.

**Do not use them as references, suggestions, or copy-paste patterns** — not for
style, not for part-B structure, not for test shape — until a future review
session explicitly blesses them. Write new days from `templates/mod.rs` and this
document. If you need a worked example, ask for the review verdict rather than
inferring one from the existing code.
