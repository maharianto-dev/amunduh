//! E2E for the Settings page: Defaults, Theme and Log level (issue #6).
use std::path::Path;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

use amunduh_app::{AppContext, SettingsEnv, app_with};
use amunduh_core::default_format::DefaultFormat;
use amunduh_core::settings::{LogLevel, Settings, Theme};
use amunduh_core::store::Store;
use amunduh_core::window::DEFAULT_WINDOW_SIZE;
use freya_testing::prelude::*;

use super::support::{
    app_is_dark, label_center, label_containing, label_exists, launch_tall_app_with, no_tools,
    settings_env,
};

/// Clicks the label with `text`; the tall test window shows the whole Settings page.
fn click(test: &mut TestingRunner, text: &str) {
    let point = label_center(test, text);
    test.click_cursor(point);
    test.sync_and_update();
}

/// Launches the app with `env` and opens the Settings page.
fn launch_settings(env: SettingsEnv) -> TestingRunner {
    let ctx = AppContext::new(Vec::new(), DEFAULT_WINDOW_SIZE, no_tools(), env);
    let mut test = launch_tall_app_with(move || app_with(ctx.clone()));
    click(&mut test, "Settings");
    test
}

/// Lets effects and the 250 ms OS-theme poll run.
fn settle(test: &mut TestingRunner) {
    test.poll(Duration::from_millis(25), Duration::from_millis(600));
}

/// Opens (or reopens) the test database in `dir`.
fn open_store(dir: &Path) -> Rc<Store> {
    Rc::new(Store::open(&dir.join("db.sqlite")).expect("opening the test store"))
}

#[test]
fn fresh_database_shows_initial_values() {
    let dir = tempfile::tempdir().unwrap();
    let initial = Settings::initial(dir.path().join("Downloads"));
    let (env, _probe) = settings_env(initial.clone(), Some(open_store(dir.path())), None);
    let mut test = launch_settings(env);
    settle(&mut test);
    assert!(label_exists(
        &test,
        &initial.download_dir.display().to_string()
    ));
    assert!(!app_is_dark(&test), "System with a light OS is light");
}

#[test]
fn changed_settings_persist_after_restart() {
    let dir = tempfile::tempdir().unwrap();
    let picked = dir.path().join("Videos");
    let initial = Settings::initial(dir.path().join("Downloads"));

    let (env, probe) = settings_env(initial, Some(open_store(dir.path())), Some(picked.clone()));
    let mut test = launch_settings(env);
    click(&mut test, "Best audio only");
    click(&mut test, "Browse…");
    click(&mut test, "Dark");
    click(&mut test, "Debug");
    assert_eq!(*probe.log_levels.borrow(), vec![LogLevel::Debug]);
    drop(test);

    // Restart: re-create the app over the same database.
    let store = open_store(dir.path());
    let saved = store.load_settings().unwrap().expect("settings were saved");
    assert_eq!(saved.format, DefaultFormat::AudioOnly.to_choice());
    assert_eq!(saved.download_dir, picked);
    assert_eq!(saved.theme, Theme::Dark);
    assert_eq!(saved.log_level, LogLevel::Debug);

    let (env, _probe) = settings_env(saved, Some(store), None);
    let mut test = launch_settings(env);
    settle(&mut test);
    assert!(label_exists(&test, &picked.display().to_string()));
    assert!(app_is_dark(&test));
}

#[test]
fn theme_switches_immediately() {
    let (env, _probe) = settings_env(
        Settings::initial(PathBuf::from("/tmp/amunduh-e2e")),
        None,
        None,
    );
    let mut test = launch_settings(env);
    settle(&mut test);
    assert!(!app_is_dark(&test));
    click(&mut test, "Dark");
    test.sync_and_update();
    assert!(app_is_dark(&test));
    click(&mut test, "Light");
    test.sync_and_update();
    assert!(!app_is_dark(&test));
}

#[test]
fn system_theme_follows_os_change_while_running() {
    let (env, probe) = settings_env(
        Settings::initial(PathBuf::from("/tmp/amunduh-e2e")),
        None,
        None,
    );
    let mut test = launch_settings(env);
    settle(&mut test);
    assert!(!app_is_dark(&test));
    probe.os_dark.set(true);
    settle(&mut test);
    assert!(app_is_dark(&test));
    probe.os_dark.set(false);
    settle(&mut test);
    assert!(!app_is_dark(&test));
}

#[test]
fn cancelled_folder_picker_keeps_value_without_error() {
    let dir = tempfile::tempdir().unwrap();
    let initial = Settings::initial(dir.path().join("Downloads"));
    let before = initial.download_dir.display().to_string();
    let store = open_store(dir.path());

    let (env, _probe) = settings_env(initial, Some(Rc::clone(&store)), None);
    let mut test = launch_settings(env);
    click(&mut test, "Browse…");
    settle(&mut test);
    assert!(label_exists(&test, &before));
    assert!(!label_containing(&test, "Couldn't"));
    assert_eq!(store.load_settings().unwrap(), None, "nothing was saved");
}
