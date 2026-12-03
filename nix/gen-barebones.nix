{...}: {
  perSystem = {
    pkgs,
    lib,
    self',
    ...
  }: {
    # `gen-barebones [ROOT]`: derive a *barebones* skeleton from the current
    # tree and commit it to the `barebones` branch — the "start from a working
    # empty workspace" reference point.
    #
    # Barebones means `crates/aoc-solutions` is emptied: no `yearNNNN/dayNN/`
    # modules, a regenerated (empty) day tree, and a Cargo.toml that carries
    # only `aoc-framework` + `linkme`. Everything else (`aoc-core`,
    # `aoc-framework`, `aoc-web`, the `aoc` binary, the root
    # `[workspace.dependencies]`) is kept as-is: unused workspace.dependencies
    # are never built, so the lock file can stay.
    #
    # The work happens in a throwaway *detached* worktree so the caller's
    # checkout is never touched (no stashing, no index churn). Nothing is
    # pushed; the branch stays local.
    packages.gen-barebones = pkgs.writeShellApplication {
      name = "gen-barebones";
      runtimeInputs = with pkgs; [coreutils git self'.packages.gen-days];
      text = ''
        usage() {
          echo "Usage: gen-barebones [ROOT]" >&2
          echo "  ROOT defaults to the enclosing git worktree root." >&2
        }

        case "''${1:-}" in
          -h | --help)
            usage
            exit 0
            ;;
        esac

        if [ $# -gt 1 ]; then
          usage
          exit 1
        fi

        # `core.fsmonitor=false`: a stale fsmonitor daemon makes git report a
        # clean tree for files that actually changed, which is exactly the kind
        # of silent wrongness a branch-producing script must not inherit.
        g() { git -c core.fsmonitor=false "$@"; }

        if [ $# -eq 1 ]; then
          root=$1
        else
          root=$(g rev-parse --show-toplevel)
        fi
        root=$(cd "$root" && pwd -P)

        solutions="$root/crates/aoc-solutions"
        if [ ! -d "$solutions" ]; then
          echo "gen-barebones: $solutions is not a directory (pass the repository root)" >&2
          exit 1
        fi

        branch=barebones
        tmp=""

        cleanup() {
          local status=$?
          if [ -n "$tmp" ] && [ -d "$tmp" ]; then
            g -C "$root" worktree remove --force "$tmp" >/dev/null 2>&1 ||
              rm -rf "$tmp"
          fi
          return $status
        }
        trap cleanup EXIT

        # The base is a throwaway commit whose tree is the *index* (i.e. the
        # staged state), parented on `main`. Using the index rather than `main`
        # itself means the skeleton reflects the work in progress without
        # requiring it to be committed first — and `main` is never moved.
        main_sha=$(g -C "$root" rev-parse --verify 'main^{commit}')
        index_tree=$(g -C "$root" write-tree)
        base=$(g -C "$root" commit-tree "$index_tree" -p "$main_sha" -m "gen-barebones base: index snapshot of $index_tree (main $main_sha)")

        tmp=$(mktemp -d "''${TMPDIR:-/tmp}/aoc-barebones.XXXXXX")
        rmdir "$tmp"
        g -C "$root" worktree add --detach "$tmp" "$base"

        src="$tmp/crates/aoc-solutions/src"

        # 1. Drop every year directory (days, notes, per-year mod.rs).
        rm -rf "$src"/year[0-9][0-9][0-9][0-9]

        # 2. Regenerate the now-empty day tree with the canonical generator, so
        #    `src/days.rs` keeps its GENERATED header and `checks.days-rs-current`
        #    still passes on this branch.
        gen-days "$tmp"

        # 3. Cargo.toml: `aoc-framework` + `linkme` only. Every helper/algorithm
        #    dependency left with the day modules.
        cat >"$tmp/crates/aoc-solutions/Cargo.toml" <<'EOF'
        [package]
        name = "aoc-solutions"
        version.workspace = true
        edition.workspace = true
        rust-version.workspace = true
        description.workspace = true
        license.workspace = true

        [lib]
        name = "aoc_solutions"

        # Barebones skeleton: only the day modules live here, and those were
        # removed. Re-add an algorithm dependency only when a day needs it.
        [dependencies]
        aoc-framework = { path = "../aoc-framework", version = "0.1.0" }
        # `linkme` is needed here, not just in the framework: `register!` expands
        # `#[::linkme::distributed_slice(...)]` in the *expanding* crate.
        linkme = { workspace = true }

        [lints]
        workspace = true
        EOF

        # 4. lib.rs: the skeleton a future user starts from.
        cat >"$src/lib.rs" <<'EOF'
        //! Registered solutions: one module per `yearNNNN/dayNN/`.
        //!
        //! This is the barebones skeleton — the day modules have been removed, so
        //! the registry is empty at runtime and `aoc run` reports that no solution
        //! is registered. The traits, error type, visualizer contract and registry
        //! a day is written against all live in [`aoc_framework`] and are
        //! re-exported below.
        //!
        //! To add a solution: drop a `yearNNNN/dayNN/mod.rs` (copy
        //! `templates/mod.rs`, or run `setup_day`), add a
        //! `crate::register!(year, day, Day);` line to it, then regenerate this
        //! directory's module tree with `nix run .#gen-days`.

        // The module tree is committed (generated by `gen-days`, see
        // `nix/gen-days.nix`): `include!(concat!(env!("OUT_DIR"), …))` would be
        // opaque to rust-analyzer.
        pub mod days;

        pub use aoc_framework::*;
        EOF

        g -C "$tmp" add -A
        if g -C "$tmp" diff --cached --quiet; then
          echo "gen-barebones: nothing to commit — is aoc-solutions already empty?" >&2
          exit 1
        fi
        g -C "$tmp" commit --quiet -m "barebones snapshot @ $main_sha"

        # The worktree is detached; push the commit onto the branch from there.
        g -C "$tmp" branch -f "$branch" HEAD
        echo "gen-barebones: $branch -> $(g -C "$tmp" rev-parse --short HEAD) (main $main_sha, not pushed)"
      '';
    };
  };
}
