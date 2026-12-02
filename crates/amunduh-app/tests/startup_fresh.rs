use amunduh_app::startup::start_in;
use amunduh_core::paths::AppDirs;
use amunduh_core::settings::{Settings, os_downloads_dir};
use amunduh_core::window::initial_window_size;

#[test]
fn fresh_start_creates_dir_db_and_todays_log() {
    let home = tempfile::tempdir().unwrap();
    let dirs = AppDirs::under_home(home.path());
    let startup = start_in(&dirs);

    assert!(startup.problems.is_empty());
    assert!(startup.store.is_some());
    assert_eq!(startup.window_size, initial_window_size(None));

    // Fresh DB: initial values, saved once so later launches read them back.
    let expected =
        Settings::initial(os_downloads_dir().expect("this machine has a Downloads folder"));
    assert_eq!(startup.settings, expected);
    assert_eq!(
        startup.store.as_ref().unwrap().load_settings().unwrap(),
        Some(expected)
    );

    assert!(dirs.root().is_dir());
    assert!(dirs.db_path().is_file());

    drop(startup); // drops the log guard, flushing logs

    let log_files: Vec<_> = std::fs::read_dir(dirs.logs_dir())
        .unwrap()
        .filter_map(|entry| entry.ok())
        .map(|entry| {
            (
                entry.file_name().to_string_lossy().into_owned(),
                entry.path(),
            )
        })
        .filter(|(name, _)| name.starts_with("amunduh.") && name.ends_with(".log"))
        .collect();

    assert_eq!(log_files.len(), 1);
    let contents = std::fs::read_to_string(&log_files[0].1).unwrap();
    assert!(contents.contains("Amunduh started"));
}
