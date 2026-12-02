use std::fs;

use amunduh_core::store::{Store, StoreError};
use tempfile::tempdir;

#[test]
fn opens_fresh_db_and_creates_file() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("db.sqlite");
    assert!(Store::open(&path).is_ok());
    assert!(path.exists());
}

#[test]
fn reopening_runs_migrations_again_without_error() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("db.sqlite");
    drop(Store::open(&path).unwrap());
    assert!(Store::open(&path).is_ok());
}

#[test]
fn missing_parent_dir_is_open_error() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("missing").join("db.sqlite");
    let err = Store::open(&path).expect_err("expected an error");
    assert!(matches!(err, StoreError::Open { .. }));
}

#[test]
fn garbage_file_is_an_error_not_a_panic() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("db.sqlite");
    fs::write(&path, vec![b'x'; 4096]).unwrap();
    let err = Store::open(&path).expect_err("expected an error");
    assert!(matches!(
        err,
        StoreError::Open { .. } | StoreError::Migrate(_)
    ));
}
