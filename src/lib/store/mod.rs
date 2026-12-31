//! The store side: Nix store path-info over the store database, as an id_effect capability,
//! the `path-info` command over it, and the program edge every id_v* Nix tool's binary shares.
//!
//! This was Industrial/assay's `nixstore` crate. Its database reads now live in id_vstore
//! (`nix_store_core::pathinfo`); what stays here is the effect side: the
//! [`PathInfoStore`] capability (live [`SqlitePathInfoStore`], [`MockPathInfoStore`] for
//! tests), [`path_info`] and its renderers, and [`edge`].

pub mod caps;
pub mod commands;
pub mod edge;
pub mod error;

use std::path::Path;

use rusqlite::Connection;

#[cfg(any(test, feature = "test-support"))]
pub use caps::MockPathInfoStore;
pub use caps::{NixstoreEnv, PathInfoService, PathInfoStore, SqlitePathInfoStore, layer};
pub use commands::{PathInfoFlags, PathInfoReport, path_info, resolve_store_root};
pub use edge::{CliError, from_result, print_line, run_main_coded, run_main_coded_by};
pub use error::InfraError;
/// One path's metadata ([`nix_store_core::pathinfo::Info`]) and the query options
/// ([`nix_store_core::pathinfo::Query`]), under nixstore's names.
pub use nix_store_core::pathinfo::{
  DEFAULT_STORE_ROOT, Info as PathInfo, Query as QueryOpts, human_bytes,
};

/// Open the database of the store at `store_root` read-only (`DbMissing` when it is not there).
pub fn open_store_db(store_root: &Path) -> Result<Connection, InfraError> {
  nix_store_core::pathinfo::open_store(store_root).map_err(InfraError::from)
}

/// Path-info for one store path; `UnknownPath` when it is not valid.
pub fn query_path_info(
  conn: &Connection,
  path: &str,
  opts: QueryOpts,
) -> Result<PathInfo, InfraError> {
  nix_store_core::pathinfo::query(conn, path, opts)?
    .ok_or_else(|| InfraError::UnknownPath(path.into()))
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::path::PathBuf;

  fn fixture_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fixtures/minimal")
  }

  #[test]
  fn queries_the_fixture() {
    let conn = open_store_db(&fixture_root()).expect("open");
    let info = query_path_info(
      &conn,
      "/nix/store/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa-a",
      QueryOpts::default(),
    )
    .expect("query");
    assert_eq!(info.nar_size, 100);
    assert_eq!(info.references.len(), 2);
  }

  #[test]
  fn unknown_path_and_missing_db() {
    let conn = open_store_db(&fixture_root()).expect("open");
    assert_eq!(
      query_path_info(&conn, "/nix/store/missing", QueryOpts::default()),
      Err(InfraError::UnknownPath("/nix/store/missing".into()))
    );
    assert_eq!(
      open_store_db(Path::new("/nonexistent")).err(),
      Some(InfraError::DbMissing(
        "/nonexistent/var/nix/db/db.sqlite".into()
      ))
    );
  }

  #[test]
  fn golden_json_matches() {
    let conn = open_store_db(&fixture_root()).expect("open");
    let all = QueryOpts {
      referrers: true,
      closure_size: true,
    };
    for (path, golden) in [
      (
        "/nix/store/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa-a",
        "golden-path-info-a.json",
      ),
      (
        "/nix/store/cccccccccccccccccccccccccccccccc-c",
        "golden-referrers-c.json",
      ),
    ] {
      let info = query_path_info(&conn, path, all).expect("query");
      let want: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(fixture_root().join(golden)).expect("golden"),
      )
      .expect("golden json");
      assert_eq!(nix_store_core::pathinfo::to_json(&info), want, "{golden}");
    }
  }
}
