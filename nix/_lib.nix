# Plain helper (underscore-prefixed => import-tree ignores it; imported by reference).
{
  inputs,
  pkgs,
  lib,
  system,
}: let
  fenixPkgs = inputs.fenix.packages.${system};

  # ---- toolchain: stable, pinned by rust-toolchain.toml ---------------------
  # The sha256 is that of the *upstream* channel-rust-stable.toml manifest, so it
  # must be refreshed whenever stable is released (independent of the fenix
  # revision). Refresh with:
  #   nix store prefetch-file --json \
  #     https://static.rust-lang.org/dist/channel-rust-stable.toml | jq -r .hash
  toolchain = fenixPkgs.fromToolchainFile {
    file = ../rust-toolchain.toml;
    sha256 = "sha256-W3A3rtdDaQW5yOvFr5JVTfngRUCKKUqPCPIW/3aH0nM=";
  };

  craneLib = (inputs.crane.mkLib pkgs).overrideToolchain toolchain;

  # commonCargoSources unions `*.rs`, `*.toml` and `Cargo.lock`, so rustfmt.toml,
  # clippy.toml, deny.toml, rust-toolchain.toml, .cargo/config.toml and
  # .config/nextest.toml are all present in the build source.
  src = lib.fileset.toSource {
    root = ../.;
    fileset = craneLib.fileset.commonCargoSources ../.;
  };

  cargoToml = builtins.fromTOML (builtins.readFile ../Cargo.toml);

  # `[workspace.metadata.package].name` is the single source of truth for the
  # derivation name (`pname`) and for `meta.mainProgram`. Renaming the crate is
  # therefore a one-line Cargo.toml edit, not a search-and-replace through Nix.
  packageName = cargoToml.workspace.metadata.package.name;

  # `license` comes from the Cargo manifest so the SPDX id has a single source of
  # truth ([workspace.package].license); `getLicenseFromSpdxId` maps "MIT" to
  # `lib.licenses.mit`.
  meta = {
    description = cargoToml.workspace.package.description;
    license = lib.getLicenseFromSpdxId cargoToml.workspace.package.license;
    mainProgram = packageName;
  };

  commonArgs = {
    inherit src;
    pname = packageName;
    version = cargoToml.workspace.package.version;
    strictDeps = true;
    nativeBuildInputs = [pkgs.pkg-config];
    # ndarray-linalg is built with the `netlib-system` feature, so it needs the
    # system LAPACK/BLAS plus a Fortran compiler at link time.
    buildInputs = [pkgs.openssl pkgs.lapack-reference pkgs.gfortran.cc];
    # NB: do NOT set `doCheck = false` here: cargoNextest reads `doCheck` and
    # silently skips running the tests ("doCheck is not set, nextest tests will
    # not run!"). Set it only on the buildPackage outputs in packages.nix.
  };

  cargoArtifacts = craneLib.buildDepsOnly commonArgs;
in {
  inherit toolchain craneLib src commonArgs cargoArtifacts meta;
  inherit packageName;
  inherit lib pkgs;
}
