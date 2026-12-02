{inputs, ...}: {
  perSystem = {
    pkgs,
    lib,
    system,
    self',
    ...
  }: let
    rust = import ./_lib.nix {inherit inputs pkgs lib system;};

    # The `aoc` binary is served from the cargo *debug* target dir instead of
    # building the release package (`self'.packages.default`) on every devshell
    # entry. CARGO_TARGET_DIR is rebound in `.envrc` (direnv, i.e. outside the
    # flake), so the devshell resolves the same value at runtime rather than at
    # eval time: an already-set value wins, otherwise it falls back to the
    # `.envrc` default `$XDG_CACHE_HOME/aoc/target`.
    aocDebugPath = ''
      export CARGO_TARGET_DIR="''${CARGO_TARGET_DIR:-''${XDG_CACHE_HOME:-$HOME/.cache}/aoc/target}"
      export PATH="$CARGO_TARGET_DIR/debug:$PATH"
    '';

    # Autocompletions for the `aoc` binary, wired into the devshell below.
    #
    # Every branch is non-fatal: `nix develop -c <cmd>` runs the shellHook in a
    # non-interactive shell, and a completion failure there would break every
    # cargo invocation. Failures (and the shell being unknown/unsupported) are
    # therefore swallowed with `2>/dev/null || true`.
    aocCompletions = ''
      if command -v aoc >/dev/null 2>&1; then
        case "''${SHELL:-}" in
          *zsh*)
            source <(aoc completions zsh) 2>/dev/null || true
            ;;
          *bash*)
            source <(aoc completions bash) 2>/dev/null || true
            ;;
          *fish*)
            aoc completions fish | source 2>/dev/null || true
            ;;
          *)
            # Unknown shell: skip completions rather than guessing.
            ;;
        esac
      fi
    '';
  in {
    devShells.default = rust.craneLib.devShell {
      checks = self'.checks;
      packages =
        [rust.toolchain pkgs.cargo-nextest pkgs.cargo-deny pkgs.cargo-audit]
        ++ rust.commonArgs.nativeBuildInputs
        ++ rust.commonArgs.buildInputs
        ++ [self'.packages.setup-day];

      # `aocDebugPath` puts `$CARGO_TARGET_DIR/debug` on PATH, so the shellHook
      # below finds the locally built `aoc` and asks it for completions.
      shellHook = aocDebugPath + aocCompletions;
    };

    formatter = pkgs.alejandra;
  };
}
