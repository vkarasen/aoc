{...}: {
  perSystem = {
    self',
    lib,
    ...
  }: {
    apps.default = {
      type = "app";
      program = lib.getExe self'.packages.default;
      meta = self'.packages.default.meta;
    };

    # `gen-barebones [ROOT]`: commit an empty-solutions skeleton to the local
    # `barebones` branch (see nix/gen-barebones.nix). Local only — never pushes.
    apps.gen-barebones = {
      type = "app";
      program = lib.getExe self'.packages.gen-barebones;
      meta.description = "Commit an emptied aoc-solutions skeleton to the barebones branch";
    };
  };
}
