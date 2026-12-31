# id_vnixq documentation

- [README](../README.md): what vnixq does, install, usage, exit codes, examples.
- [AGENTS.md](../AGENTS.md): layout, commands, rules, gotchas, releases.

## Design in short

- **Value algebra** (`path`, `predicate`, `normalize`, `diff`, `force_path`): pure
  functions over `serde_json::Value`; `Result` where a path can fail.
- **Capabilities**: `JsonSource` (read a JSON document from a file or stdin) and
  `store::PathInfoStore` (path-info for a store path). Each has a live implementation and
  an in-memory one for tests (`MockJsonSource`, `store::MockPathInfoStore`, behind the
  `test-support` feature for dependents).
- **Commands** are `Effect`s over those capabilities and return typed reports
  (`JsonReport`, `DiffReport`, `store::PathInfoReport`) that render at the edge.
- **Edge** (`edge`): `run_main_coded` maps a typed failure to the command's exit code,
  a defect to 101 and Ctrl-C to 130; `print_line` writes stdout as an effect.
- **path-info** reads the store database through id_vstore's `pathinfo` (one read-only
  connection per layer, closed by the layer's finalizer).
