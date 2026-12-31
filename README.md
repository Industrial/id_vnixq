# id_vnixq

Crate `id_vnixq`, binary `vnixq`: JSON/attrpath queries (`get`, `has-attrs`, `subset`,
`force-path`, `normalize`, `diff`) and Nix store `path-info` over the store database, on
[id_effect](https://crates.io/crates/id_effect) 0.13. Formerly the `nixq` and `nixstore`
crates of [Industrial/assay](https://github.com/Industrial/id_vassay) (now id_vassay),
which uses this crate for its value-mode claims and its `pathInfo` claim.

## What it does

Tests and scripts about Nix configurations keep asking the same questions of JSON: is
there a value at `a.b[0]`, does this object have these attributes, is this document a
structural subset of that one, what is the difference between two evaluations. `vnixq`
answers them with exit codes a shell can branch on, and reads Nix store path-info
straight from the store database (`db.sqlite`, read-only, no daemon, no root) in the shape
`nix path-info --json` prints.

The library is the same algebra for Rust callers (`value_has_attrs`,
`value_contains_subset`, `normalize_value`, `structural_diff`), the `PathInfoStore`
capability over [id_vstore](https://github.com/Industrial/id_vstore)'s `pathinfo`, and the
program edge (`edge`: exit codes, stdout) that vdrv, vnixfetch and assay share.

## Install

```sh
nix run github:Industrial/id_vnixq -- --help      # or as a flake input, tag-pinned
cargo install id_vnixq
```

As a library: `nixq = { package = "id_vnixq", version = "=0.1.0" }` keeps `nixq::…`
paths. Pin `id_effect = "=0.13.0"` too: types from two id_effect versions do not unify.

## Usage

```sh
vnixq get a.b[0] -f value.json           # print the value at an attrpath
echo '{"a":1}' | vnixq has-attrs a         # exit 0 when every attribute is there
vnixq subset -f actual.json --expected expect.json
vnixq force-path a.b c -f value.json       # exit 0 when every attrpath resolves
vnixq normalize -f value.json              # sorted keys, canonical JSON
vnixq diff -f left.json --right right.json # structural diff; nothing when equal
vnixq path-info [--json] [-s] [-S] [-h] [--sigs] [--referrers] [--store DIR] PATH...
```

`-f`/`--file` defaults to `-` (stdin). `path-info` reads `{store}/var/nix/db/db.sqlite`
with `--store` defaulting to `/nix`: `-s` the NAR size, `-S` the closure size, `-h`
human-readable sizes, `--sigs` signatures, `--referrers` the paths that reference it,
`--json` the `nix path-info --json` (v1) object keyed by path.

Exit codes: `0` ok, predicate true, documents equal; `1` predicate false, documents
differ, or a typed failure of a JSON command (I/O, bad JSON, attrpath); `2` usage errors
and any `path-info` failure (unknown path, missing database); `101` a defect; `130`
Ctrl-C (finalizers run).

## Configuration

None: everything is a flag. The store root is `--store` (default `/nix`).

## Examples

```sh
$ echo '{"a":{"b":[1,2]}}' | vnixq get 'a.b[1]'
2
$ echo '{"a":1}' | vnixq has-attrs a b; echo $?
1
$ vnixq path-info --store fixtures/minimal -sSh /nix/store/cccccccccccccccccccccccccccccccc-c
/nix/store/cccccccccccccccccccccccccccccccc-c	50B	50B
```

## How it works

Pure value algebra (`path`, `predicate`, `normalize`, `diff`, `force_path`), I/O behind the
`JsonSource` capability (`FsJsonSource` live, `MockJsonSource` in tests), commands as
`Effect`s returning typed reports rendered at the edge, and `id_effect_cli::run_main` for
the exit codes. `store` is the path-info side: `PathInfoStore` with a live
`SqlitePathInfoStore` (one read-only connection per layer) and `MockPathInfoStore`
(feature `test-support`). See [docs/README.md](docs/README.md).

## Development

`devenv shell -- check` (fmt, clippy, tests, package), `bdd` (every test), `lint`,
`docs`, `coverage` (id_vcov, gated by `coverage.toml`), `devenv test` (CI's gate). The
binary's exit codes and stdout are pinned in `tests/bin_contract.rs` against
`tests/golden/`; re-bless with `BLESS=1 cargo test --test bin_contract`.

The crate is Rust as it left assay; a port to Voltaic, and its tests to id_vbdd
scenarios, is the next step of the id_v* standard.
