# The vnixq binary, built from Cargo.lock alone: no generated Cargo.nix,
# so a dependency bump (equilibrium's, or anyone's) needs no regeneration step.
{
  lib,
  rustPlatform,
}: let
  manifest = (lib.importTOML ../Cargo.toml).package;
in
  rustPlatform.buildRustPackage {
    pname = manifest.name;
    inherit (manifest) version;
    src = lib.fileset.toSource {
      root = ../.;
      fileset = lib.fileset.unions [../Cargo.toml ../Cargo.lock ../src ../tests ../fixtures];
    };
    cargoLock.lockFile = ../Cargo.lock;
    # Link rusqlite's bundled SQLite (through id_vstore): nixpkgs' cargoUseSystemLibs hook would
    # point libsqlite3-sys at a system libsqlite3 the sandbox does not have (`-lsqlite3` fails).
    dontCargoUseSystemLibs = true;
    # The unit tests and the binary's contract (tests/bin_contract.rs).
    doCheck = true;
    meta = {
      inherit (manifest) description;
      homepage = manifest.repository;
      license = lib.licenses.mit;
      platforms = lib.platforms.unix;
      mainProgram = "vnixq";
    };
  }
