{inputs, ...}: {
  perSystem = {
    pkgs,
    lib,
    system,
    self',
    ...
  }: let
    rust = import ./_lib.nix {inherit inputs pkgs lib system;};

    # `aoc` is deliberately NOT put on PATH: CARGO_TARGET_DIR is shared across
    # worktrees, so a bare `aoc` would point at whichever checkout built last.
    # Use `cargo run -p aoc -- <args>` instead.
    #
    # CARGO_TARGET_DIR is rebound in `.envrc` (direnv, i.e. outside the flake),
    # so the devshell resolves the same value at runtime rather than at eval
    # time: an already-set value wins, otherwise it falls back to the `.envrc`
    # default `$XDG_CACHE_HOME/aoc/target`.
    cargoTargetDir = ''
      export CARGO_TARGET_DIR="''${CARGO_TARGET_DIR:-''${XDG_CACHE_HOME:-$HOME/.cache}/aoc/target}"
    '';
  in {
    devShells.default = rust.craneLib.devShell {
      checks = self'.checks;
      packages =
        [rust.toolchain pkgs.cargo-nextest pkgs.cargo-deny pkgs.cargo-audit]
        ++ rust.commonArgs.nativeBuildInputs
        ++ rust.commonArgs.buildInputs
        ++ [self'.packages.setup-day];

      # Only exports `CARGO_TARGET_DIR`; it does not put `aoc` on PATH (see the
      # `cargoTargetDir` comment above).
      shellHook = cargoTargetDir;
    };

    formatter = pkgs.alejandra;
  };
}
