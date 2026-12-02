use amunduh_app::startup::{DB_OPEN_FAILED, start_in};
use amunduh_app::{AppContext, app_with};
use amunduh_core::paths::AppDirs;
use amunduh_core::window::{DEFAULT_WINDOW_SIZE, WindowSize};

use super::support::{label_exists, launch_app_with, no_settings, no_tools};

#[test]
fn database_failure_shows_error_toast_and_is_logged() {
    let home = tempfile::tempdir().unwrap();
    let dirs = AppDirs::under_home(home.path());
    // A folder where the DB file should be makes opening it fail.
    std::fs::create_dir_all(dirs.root().join("db.sqlite")).unwrap();

    let startup = start_in(&dirs);
    assert!(startup.store.is_none());
    assert!(startup.problems.iter().any(|p| p == DB_OPEN_FAILED));

    let ctx = AppContext::new(
        startup.problems.clone(),
        startup.window_size,
        no_tools(),
        no_settings(),
    );
    let test = launch_app_with(move || app_with(ctx.clone()));
    assert!(label_exists(&test, DB_OPEN_FAILED));
    assert!(label_exists(&test, "Your downloads will appear here."));
    drop(test);
    drop(startup);

    let log = read_single_log(&dirs);
    assert!(log.contains("could not open the database"));
}

#[test]
fn window_size_is_tracked_from_the_window() {
    let ctx = AppContext::new(Vec::new(), DEFAULT_WINDOW_SIZE, no_tools(), no_settings());
    let tracked = ctx.window_size();
    let _test = launch_app_with(move || app_with(ctx.clone()));

    assert_eq!(
        tracked.get(),
        WindowSize {
            width: 1000.0,
            height: 700.0
        }
    );
}

/// Reads the single `amunduh.*.log` file in the logs dir.
fn read_single_log(dirs: &AppDirs) -> String {
    let path = std::fs::read_dir(dirs.logs_dir())
        .unwrap_or_else(|e| panic!("reading logs dir: {e}"))
        .filter_map(Result::ok)
        .find(|entry| {
            let file_name = entry.file_name();
            let name = file_name.to_string_lossy();
            name.starts_with("amunduh.") && name.ends_with(".log")
        })
        .unwrap_or_else(|| panic!("no amunduh.*.log in {}", dirs.logs_dir().display()))
        .path();
    std::fs::read_to_string(path).unwrap_or_else(|e| panic!("reading log file: {e}"))
}
