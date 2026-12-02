# Advent of Code — Rust

Solutions to [Advent of Code](https://adventofcode.com/) in Rust, one year at a
time: a single `aoc` binary that runs registered solutions, fetches puzzle
inputs, and submits answers.

Today the repo covers **2024** (days 1–16 and 24). The layout is already
multi-year — `crates/aoc/src/year2024/dayNN/` — so a new season is a new
`year<YYYY>/` directory, not a new crate.

## Architecture

Three workspace crates, split by what they need: pure problem-solving code, the
CLI, and the network layer.

**`crates/aoc-core`** — shared, problem-agnostic helpers that every year can
reuse. `table` (an `ndarray`-backed `CharTable` grid plus `parse_char_table`
and `Vec2`-based index/direction types), `graph` (a `petgraph` node map keyed
by grid positions, with `get_node_or_insert`), `parse` (small `nom` helpers such
as `parse_usize`/`parse_isize`). Depends on nothing AoC-specific.

**`crates/aoc`** — a lib **and** a bin. The lib is the solution registry: one
module per puzzle under `src/year<YYYY>/day<NN>/`, each implementing the
`Solution` trait (see [Writing a day](#writing-a-day)). `src/prelude.rs` is the
shared import surface (`Answer`, `AocError`, the trait); `src/registry.rs`
holds the `linkme` distributed slices the binary looks solutions up in. The bin
(`src/main.rs`) is the `aoc` CLI: argument parsing, input resolution, answer
printing, submission, and the TUI event loop. The library never depends on
`anyhow` — it speaks `AocError` and the binary translates.

**`crates/aoc-web`** — the adventofcode.com client, deliberately CLI-free so it
can be reused: session-cookie loading, input download with an XDG cache, and
answer submission (including rate-limit/too-high/too-low outcome parsing).

## Quick start

Everything runs through the Nix flake; there is no separate Rust install step.

```sh
nix develop            # or: direnv allow  (the .envrc calls `use flake`)
```

The devshell pins the stable Rust toolchain from `rust-toolchain.toml` plus
`cargo-nextest`, `cargo-deny`, `cargo-audit`, and `setup_day`.

Next, give the CLI your adventofcode.com session cookie. Either export it:

```sh
export AOC_SESSION=<cookie value>
```

or write it to the config file (first line is used, nothing else in the file
matters):

```sh
mkdir -p ~/.config/aoc
printf '%s\n' '<cookie value>' > ~/.config/aoc/session
```

Grab the value from your browser's adventofcode.com cookies (the `session`
cookie) — it is the same string `curl` examples in the AoC docs use.

Then just run something:

```sh
aoc run                # newest registered solution; input is fetched on first use
```

`aoc` is the flake's binary. Inside the devshell it is not on `PATH`, so call it
as `nix run . -- <args>` (or `cargo run -- <args>`); a `nix build` produces
`./result/bin/aoc`. The commands below are written as `aoc …` for brevity.

## CLI reference

Two different defaults are worth knowing up front, because they differ:

- **`run` uses the newest *registered* solution** — the highest year, then the
  highest day, that has code in this repo. With only 2024 present, `aoc run`
  runs 2024 day 24.
- **`fetch` / `submit` / `view-input` use the newest *released* puzzle** — per
  Advent of Code's calendar (today's local date), independent of what is
  implemented here.

Inputs are cached at `$XDG_CACHE_HOME/aoc/inputs/<year>/day<NN>.txt`
(`~/.cache/aoc/inputs/2024/day07.txt`), and are downloaded transparently on a
cache miss.

### `aoc run`

```
aoc run [DAY] [--year <YEAR>] [--part <a|b>] [--tui] [-i|--input <PATH>]
```

Solves a day and prints `part a: <answer>` / `part b: <answer>`. A day whose
part B is still unsolved prints `part b: not implemented yet` (and exits
non-zero if you asked for `--part b` specifically).

```sh
aoc run 7                      # 2024 day 7, both parts
aoc run --year 2024 --part a 3 # only part A of day 3
aoc run 7 -i fixtures/day07.txt # run against a file instead of the cache
```

`-i/--input` is a manual override for the cache: point it at a file, or at a
directory, in which case `<dir>/dayNN.txt` is read.

### `aoc run --tui`

```
aoc run [DAY] [--year <YEAR>] --tui
```

Runs the day as an interactive TUI instead of printing answers. Only days that
ship a `Visualize` implementation have this mode; asking for one that does not
lists the available `(year, day)` pairs in the error message.

Keys: **space** play/pause, **→** (or **n**, **enter**) advance one step,
**q** (or **esc**) quit. Playback auto-pauses when the visualizer runs out of
steps.

```sh
aoc run 15 --tui
```

### `aoc fetch`

```
aoc fetch [DAY] [--year <YEAR>]
```

Downloads a puzzle input into the cache and prints the path, noting whether it
was `(downloaded <year> day <day>)` or `(already cached)`.

```sh
aoc fetch          # newest released puzzle
aoc fetch 3 --year 2024
```

### `aoc submit`

```
aoc submit [DAY] --part <a|b> --answer <VALUE> [--year <YEAR>]
```

Submits an answer to adventofcode.com. `--part` and `--answer` are required.
A correct answer (or an already-solved day) exits 0; anything else — wrong
answer, too high/low, rate limit, "too soon", wrong level — prints the reason
and exits non-zero, so scripts can tell the cases apart.

```sh
aoc submit 7 --part a --answer 1234
aoc submit 3 --year 2024 --part b --answer 42
```

### `aoc view-input`

```
aoc view-input [DAY] [--year <YEAR>]
```

Opens the day's input in a pager: `$PAGER` if set and non-empty, otherwise
`less`. Fetches into the cache first if needed.

```sh
aoc view-input      # newest released puzzle
aoc view-input 12
```

## Writing a day

Scaffold the module from inside the devshell:

```sh
nix develop -c setup_day 17           # crates/aoc/src/year2024/day17/mod.rs
nix develop -c setup_day 5 --year 2025
```

`setup_day` copies `templates/mod.rs` into
`crates/aoc/src/year<YYYY>/day<NN>/mod.rs` and `git add`s it. It does not fetch
the input — that happens automatically the first time you `aoc run` the day.

Everything else is automatic: `crates/aoc/build.rs` discovers every
`src/year*/day*/` directory and generates the module tree, and each day
registers itself:

```rust
crate::register!(2024, 24, Day);
```

The registry is a `linkme` distributed slice (`DAYS`), so there is no `match`
arm or module list to update by hand.

### The `Solution` trait

Defined in `crates/aoc/src/prelude.rs`:

```rust
pub type Answer = usize;

pub trait Solution: FromStr<Err = AocError> {
    fn part_a(&self) -> Result<Answer, AocError>;
    fn part_b(&self) -> Option<Result<Answer, AocError>>;
}
```

- `part_a` is required; `part_b` returns `Option` so a day can be registered
  before part B exists — `None` is what prints "not implemented yet".
- The trait is `FromStr`, which is the parse-once rule made structural: the
  input string is parsed **exactly once**, into the `Day` model. Part B
  transforms that model or reuses part A's routines over it; it never re-parses
  the input. Tests parse the example fixture once too.
- Answers are `usize`, errors are `AocError` (`AocError::Parse` for parse
  failures).

### Optional TUI mode

A day can also implement `crate::viz::Visualize` and register a constructor:

```rust
impl crate::viz::Visualize for Viz {
    fn draw(&self, frame: &mut ratatui::Frame<'_>);
    fn advance(&mut self) -> bool;   // false = out of steps, auto-pause
}

fn visualize(input: &str) -> Result<Box<dyn crate::viz::Visualize>, AocError>;

crate::register_visualize!(YEAR, DAY, visualize);
```

The binary owns the terminal, the event loop, and the frame timing; a day only
paints its state and steps it. This is what `aoc run --tui` drives (see the
commented-out Tier 3 block at the bottom of the template).

### The template

`templates/mod.rs` is a heavily commented, reuse-first scaffold, and it is worth
reading before writing a day from scratch. Its central advice is to decide how
part B reuses part A *before* writing part A, picking one of:

| Case | Shape |
| --- | --- |
| run-longer | one algorithm, bigger N (`self.solve(1)` vs `self.solve(2)`) |
| transform-then-rerun | part B runs the same solver over a transformed model |
| new-algorithm | only the parsed model is shared; add a second function |
| oracle / search | part A's routine run over a generated candidate space |
| projection | heavy work hoisted into `FromStr`; parts become thin aggregations |
| flag-knob | one algorithm parameterised by a bool or an operation table |

There is deliberately no "re-parse" case. The template also ships an
`rstest` fixture pair (raw example + expected parsed model) and stubbed part
tests to uncomment.

## Testing & quality

```sh
cargo test                            # plain cargo
cargo nextest run                     # nextest runner
cargo xtest                           # alias for `nextest run --workspace`
```

```sh
cargo clippy --all-targets -- --deny warnings
cargo deny check                      # dependency policy from deny.toml
cargo audit                           # RUSTSEC advisories
nix fmt                               # alejandra (Nix sources)
nix flake check                       # everything below, in the sandbox
```

`nix flake check` runs the checks defined in `nix/checks.nix`:

| Check | What it does |
| --- | --- |
| `build` | full workspace build |
| `fmt` | `cargo fmt --check` (`rustfmt.toml`) |
| `clippy` | `cargo clippy --all-targets -- --deny warnings` (`clippy.toml`) |
| `doc` | `cargo doc` with `RUSTDOCFLAGS=--deny warnings` |
| `doctest` | doctests (which nextest does not run) |
| `nextest` | the test suite via nextest (`.config/nextest.toml`) |
| `audit` | `cargo audit` against the pinned `advisory-db` flake input |
| `deny` | `cargo deny` for bans/licenses/sources — advisories are covered by `audit`, because `deny` cannot reach the network in the sandbox |

Per-day tests live next to the solution (`mod.rs`); shared helpers are tested in
their own crates in `aoc-core` / `aoc-web`.

The build is native-only (`x86_64-linux`): `ndarray-linalg` uses the
`netlib-system` feature and links the system LAPACK/BLAS plus gfortran, both
supplied by the flake.

## Direction (planned)

The structure is in place; the content is not. What is planned, roughly in
order of value:

- **More years.** Adding a 2025 season means a new `crates/aoc/src/year2025/`
  directory and `setup_day --year 2025` — the registry, the CLI, and the input
  cache are already year-aware. Only 2024 exists today.
- **More 2024 days.** The season is partially solved (1–16, 24); remaining days
  are `setup_day` away.
- **Growing the shared generic libs.** `aoc-core` today is char tables, a small
  `petgraph` helper, and a couple of parsers; recurring shapes (interval sets,
  pathfinding, coordinate geometry, search combinators) should land there rather
  than be copied per day.
- **More TUI and web tooling.** Visualizers are opt-in per day and only a few
  days have one; and `aoc-web` currently covers fetch/submit only — richer
  submission state (per-day solved status, timing) would be the natural next
  step.

## License

MIT — see [LICENSE](LICENSE).
