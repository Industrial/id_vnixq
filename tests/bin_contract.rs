//! Pins the `vnixq` binary's exit codes and stdout: the JSON commands (nixq's suite) and
//! `path-info` (with the cases of the retired `nixstore` binary, whose failures exit 1 there
//! and 2 here).

mod support;

const BIN: &str = env!("CARGO_BIN_EXE_vnixq");
const STORE: &str = "fixtures/minimal";
const A: &str = "/nix/store/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa-a";
const C: &str = "/nix/store/cccccccccccccccccccccccccccccccc-c";

bin_case!(get_found, ["get", "a.b"], stdin: Some(r#"{"a":{"b":1}}"#), exit: 0, golden: true);
bin_case!(get_missing, ["get", "a.zz"], stdin: Some(r#"{"a":{"b":1}}"#), exit: 1, golden: true);
bin_case!(has_attrs_true, ["has-attrs", "a", "b"], stdin: Some(r#"{"a":1,"b":2}"#), exit: 0, golden: true);
bin_case!(has_attrs_false, ["has-attrs", "a", "b"], stdin: Some(r#"{"a":1}"#), exit: 1, golden: true);
bin_case!(normalize, ["normalize"], stdin: Some(r#"{"b":2,"a":[3,1]}"#), exit: 0, golden: true);
bin_case!(normalize_bad_json, ["normalize"], stdin: Some("not json"), exit: 1, golden: true);
bin_case!(path_info_text, ["path-info", "--store", STORE, A], stdin: None, exit: 0, golden: true);
bin_case!(path_info_json, ["path-info", "--store", STORE, "--json", A], stdin: None, exit: 0, golden: true);
bin_case!(path_info_unknown, ["path-info", "--store", STORE, "/nix/store/missing"], stdin: None, exit: 2, golden: true);
bin_case!(store_path_info_sizes_human, ["path-info", "--store", STORE, "-s", "-S", "-h", C], stdin: None, exit: 0, golden: true);
bin_case!(store_path_info_referrers_json, ["path-info", "--store", STORE, "--referrers", "--json", C], stdin: None, exit: 0, golden: true);
bin_case!(store_path_info_db_missing, ["path-info", "--store", "/nonexistent", A], stdin: None, exit: 2, golden: true);
bin_case!(path_info_no_paths, ["path-info", "--store", STORE], stdin: None, exit: 2, golden: false);
bin_case!(usage_error, ["bogus"], stdin: None, exit: 2, golden: false);
bin_case!(subset_true, ["subset", "--expected", "fixtures/json/expected.json"], stdin: Some(r#"{"a":1,"b":2}"#), exit: 0, golden: false);
bin_case!(force_path_missing, ["force-path", "a", "zz"], stdin: Some(r#"{"a":1}"#), exit: 1, golden: false);
bin_case!(diff_differs, ["diff", "--right", "fixtures/json/right.json"], stdin: Some(r#"{"a":1}"#), exit: 1, golden: true);
bin_case!(diff_equal, ["diff", "--right", "fixtures/json/expected.json"], stdin: Some(r#"{"a":1}"#), exit: 0, golden: true);
bin_case!(store_path_info_sizes_sigs, ["path-info", "--store", STORE, "-s", "-S", "--sigs", C], stdin: None, exit: 0, golden: true);
bin_case!(store_path_info_referrers_text, ["path-info", "--store", STORE, "--referrers", C], stdin: None, exit: 0, golden: true);
