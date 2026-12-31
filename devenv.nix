# The development environment, for people and agents alike.
#
#   devenv shell              a shell with the toolchain; installs the git hooks, runs none
#   devenv shell -- CMD       one command with the toolchain, no interactive shell
#   devenv shell -- bdd       every test: the unit tests and the binary's contract
#   devenv shell -- lint      cargo fmt --check, clippy -D warnings, rustdoc -D warnings
#   devenv shell -- docs      fails while a `<!-- fill -->` is left in the Markdown
#   devenv shell -- coverage  line coverage, gated by coverage.toml
#   devenv test               the gate CI runs: `check`, then `check-nix`
#
# `check` is cargo only,
# `check-nix` builds the flake's checks (the package, tests in the Nix sandbox).
#
# This is id_vtemplate's environment for a crate that is still Rust (it moved out of
# Industrial/assay as it was): no voltaic and no vbdd, the same gates and job names.
#
# Every gate is a moon task (moon.yml); the scripts below only run `moon run repo:<gate>`.
# moon replays a gate whose inputs have not changed since a run in this checkout or in
# any worktree of it, so a new worktree does not start cold.
{pkgs, ...}: let
  # llvm-cov and llvm-profdata must read the profiles rustc writes, so they come
  # from the LLVM rustc itself was built with, not from whatever llvm is newest.
  inherit (pkgs.rustc.llvmPackages) llvm;
  # A flake input of flake.nix at its flake.lock pin (equilibrium moves the id_v*
  # ones there). flake.nix's outputs never use these inputs: they are for this file.
  pinned = name: let
    inherit ((builtins.fromJSON (builtins.readFile ./flake.lock)).nodes.${name}) locked;
  in
    builtins.getFlake "github:${locked.owner}/${locked.repo}/${locked.rev}?narHash=${locked.narHash}";
  # id_vcov built by its overlay on this environment's nixpkgs.
  inherit ((pinned "id_vcov").overlays.default pkgs pkgs) id_vcov;
  # moon, the task runner behind the gates (moon.yml), from its GitHub release
  # (x86_64-linux). >= 2.5 for the shared worktree cache (.moon/workspace.yml).
  moon = pkgs.stdenv.mkDerivation {
    pname = "moon-cli";
    version = "2.6.2";
    src = pkgs.fetchurl {
      url = "https://github.com/moonrepo/moon/releases/download/v2.6.2/moon_cli-x86_64-unknown-linux-gnu.tar.xz";
      sha256 = "021s9zw61jwcmvcafa6zxdyx9cx498p4ds6wkp04x2g0m7190d8h";
    };
    nativeBuildInputs = [pkgs.autoPatchelfHook];
    buildInputs = [pkgs.stdenv.cc.cc.lib];
    installPhase = ''
      runHook preInstall
      install -Dm755 moon $out/bin/moon
      runHook postInstall
    '';
    meta = {
      description = "moon, the task runner (moonrepo)";
      homepage = "https://moonrepo.dev";
      license = pkgs.lib.licenses.mit;
      platforms = ["x86_64-linux"];
    };
  };
  # The unit tests for the pre-commit hook, under a memory cap, as moon's `test` task, so an
  # unchanged tree is a cache hit. VBDD_HOOK_WRAP replaces the cap (`env` for none);
  # VBDD_HOOK_FAST=0 skips the hook, for people in a hurry; agents never set it.
  testFast = pkgs.writeShellScript "test-fast" ''
    set -euo pipefail
    if [ "''${VBDD_HOOK_FAST:-1}" = 0 ]; then
      echo "test-fast: skipped (VBDD_HOOK_FAST=0)"
      exit 0
    fi
    exec ''${VBDD_HOOK_WRAP:-systemd-run --user --scope -q -p MemoryMax=8G --} ${moon}/bin/moon run repo:test
  '';
in {
  languages.rust.enable = true;

  packages = [
    pkgs.alejandra
    pkgs.git
    pkgs.gitleaks
    pkgs.gh
    pkgs.jq
    pkgs.cargo-llvm-cov
    id_vcov
    moon
  ];

  env = {
    LLVM_COV = "${llvm}/bin/llvm-cov";
    LLVM_PROFDATA = "${llvm}/bin/llvm-profdata";
    # moon looks up changed files in CI (base: GITHUB_BASE_REF), and on the shallow clone
    # actions/checkout makes, `main` is not there: `git diff main HEAD` fails and so does
    # every gate. No gate runs `--affected`, and `moon run repo:<gate>` runs its target
    # whatever changed, so compare HEAD with itself.
    MOON_BASE = "HEAD";
  };

  # Each script runs the moon task of its name; the commands are in moon.yml.
  scripts = {
    check.exec = ''
      exec moon run repo:check
    '';
    check-nix.exec = ''
      exec moon run repo:check-nix
    '';
    bdd.exec = ''
      exec moon run repo:bdd
    '';
    lint.exec = ''
      exec moon run repo:lint
    '';
    docs.exec = ''
      exec moon run repo:docs
    '';
    # cargo llvm-cov, then id_vcov check against coverage.toml's `min` (hand-written Rust
    # counts as it is). The table is also kept in target/cov.txt, for CI's job summary.
    coverage.exec = ''
      exec moon run repo:coverage
    '';
  };

  # Hooks run at commit time only; entering the shell installs them and runs nothing.
  git-hooks.hooks = {
    rustfmt.enable = true;
    alejandra.enable = true;
    gitleaks = {
      enable = true;
      name = "gitleaks";
      # gitleaks shells out to git, which the hook environment does not have.
      entry = "${pkgs.writeShellScript "gitleaks-staged" ''
        export PATH=${pkgs.git}/bin:$PATH
        exec ${pkgs.gitleaks}/bin/gitleaks git --pre-commit --staged --redact --no-banner
      ''}";
      pass_filenames = false;
    };
    # The unit tests, a few seconds when warm.
    test-fast = {
      enable = true;
      name = "unit tests";
      entry = "${testFast}";
      files = "\\.(rs|toml|lock)$";
      pass_filenames = false;
    };
  };

  enterTest = ''
    check
    check-nix
  '';
}
