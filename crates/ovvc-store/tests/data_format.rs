//! The data layout version and the migration gate.

use ovvc_core::data_format::{DATA_FORMAT_FILE, DATA_FORMAT_VERSION, needs_migration, read, write};
use ovvc_store::Store;
use tempfile::tempdir;

#[test]
fn a_fresh_store_records_the_current_layout() {
    let dir = tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();
    assert_eq!(store.data_version(), DATA_FORMAT_VERSION);
    assert_eq!(store.migrated_from(), None);
    assert_eq!(read(dir.path()).unwrap(), Some(DATA_FORMAT_VERSION));
    assert!(dir.path().join(DATA_FORMAT_FILE).exists());
}

#[test]
fn an_older_layout_is_migrated_and_reported() {
    let dir = tempdir().unwrap();
    write(dir.path(), 0).unwrap();
    assert!(needs_migration(dir.path()).unwrap());
    let store = Store::open(dir.path()).unwrap();
    assert_eq!(store.data_version(), DATA_FORMAT_VERSION);
    assert_eq!(store.migrated_from(), Some(0));
    assert_eq!(read(dir.path()).unwrap(), Some(DATA_FORMAT_VERSION));
}

#[test]
fn a_reopen_does_not_report_a_migration() {
    let dir = tempdir().unwrap();
    let first = Store::open(dir.path()).unwrap();
    assert_eq!(first.data_version(), DATA_FORMAT_VERSION);
    drop(first);
    let second = Store::open(dir.path()).unwrap();
    assert_eq!(second.migrated_from(), None);
}

#[test]
fn a_newer_layout_is_refused() {
    let dir = tempdir().unwrap();
    write(dir.path(), DATA_FORMAT_VERSION + 1).unwrap();
    let error = Store::open(dir.path())
        .err()
        .expect("a newer layout must be refused")
        .to_string();
    assert!(
        error.contains("newer"),
        "a newer layout must be refused, got: {error}"
    );
}

#[test]
fn a_legacy_directory_without_a_version_is_migrated() {
    let dir = tempdir().unwrap();
    // A guild directory without a version file is the layout written before
    // the version gate. The store adds the file and reports the upgrade.
    std::fs::create_dir_all(dir.path().join("guilds")).unwrap();
    std::fs::write(dir.path().join("guilds").join("placeholder"), b"").unwrap();
    assert!(needs_migration(dir.path()).unwrap());
    let store = Store::open(dir.path()).unwrap();
    assert_eq!(store.migrated_from(), Some(0));
    assert_eq!(read(dir.path()).unwrap(), Some(DATA_FORMAT_VERSION));
}
