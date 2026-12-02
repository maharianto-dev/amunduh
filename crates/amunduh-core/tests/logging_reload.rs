use std::path::PathBuf;

use amunduh_core::logging::init_logging;
use amunduh_core::settings::LogLevel;

#[test]
fn level_changes_while_running() {
    let dir = tempfile::tempdir().unwrap();
    let guard = init_logging(dir.path(), LogLevel::Info).unwrap();
    let handle = guard.level_handle();

    tracing::debug!("debug before switch");
    handle.set(LogLevel::Debug).unwrap();
    tracing::debug!("debug after switch");
    handle.set(LogLevel::Info).unwrap();
    tracing::debug!("debug after switching back");

    drop(guard); // flushes pending events to disk.

    let entries: Vec<PathBuf> = std::fs::read_dir(dir.path())
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    assert_eq!(entries.len(), 1, "expected exactly one log file");

    let contents = std::fs::read_to_string(&entries[0]).unwrap();
    assert!(contents.contains("debug after switch"));
    assert!(!contents.contains("debug before switch"));
    assert!(!contents.contains("debug after switching back"));
}
