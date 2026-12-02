{inputs, ...}: {
  perSystem = {
    pkgs,
    lib,
    system,
    ...
  }: let
    rust = import ./_lib.nix {inherit inputs pkgs lib system;};
  in {
    packages.default = rust.craneLib.buildPackage (rust.commonArgs
      // {
        inherit (rust) cargoArtifacts;
        doCheck = false;
        meta = rust.meta;
      });
  };
}
