use std::path::PathBuf;

use amunduh_core::logging::init_logging;
use amunduh_core::settings::LogLevel;

#[test]
fn writes_todays_log_file_at_the_chosen_level() {
    let dir = tempfile::tempdir().unwrap();
    let guard = init_logging(dir.path(), LogLevel::Info).unwrap();

    tracing::info!("hello from the test");
    tracing::debug!("hidden debug line");

    drop(guard); // flushes pending events to disk.

    let entries: Vec<PathBuf> = std::fs::read_dir(dir.path())
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    assert_eq!(entries.len(), 1, "expected exactly one log file");

    let name = entries[0]
        .file_name()
        .unwrap()
        .to_string_lossy()
        .into_owned();
    validate_daily_name(&name);

    let contents = std::fs::read_to_string(&entries[0]).unwrap();
    assert!(contents.contains("hello from the test"));
    assert!(!contents.contains("hidden debug line"));

    assert!(init_logging(dir.path(), LogLevel::Debug).is_err());
}

/// Checks the name is shaped `amunduh.YYYY-MM-DD.log` (UTC date, not recomputed).
fn validate_daily_name(name: &str) {
    let rest = name.strip_prefix("amunduh.").unwrap();
    let middle = rest.strip_suffix(".log").unwrap();
    assert_eq!(middle.len(), 10);
    for (i, c) in middle.chars().enumerate() {
        if i == 4 || i == 7 {
            assert_eq!(c, '-');
        } else {
            assert!(c.is_ascii_digit());
        }
    }
}
