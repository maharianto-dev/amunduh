use std::path::{Path, PathBuf};

use amunduh_core::filename_template::{FilenameTemplate, Part, Token};
use amunduh_core::format::{FormatChoice, GenericFormat, Selection};
use amunduh_core::settings::{LogLevel, Settings, Theme};
use amunduh_core::store::Store;
use amunduh_core::window::WindowSize;

fn open(path: &Path) -> Store {
    Store::open(path).unwrap()
}

#[test]
fn fresh_db_has_no_settings_or_window_size() {
    let dir = tempfile::tempdir().unwrap();
    let store = open(&dir.path().join("store.sqlite"));
    assert_eq!(store.load_settings().unwrap(), None);
    assert_eq!(store.load_window_size().unwrap(), None);
}

#[test]
fn settings_round_trip_across_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("store.sqlite");
    let saved = Settings {
        format: FormatChoice::new(None, Some(Selection::Generic(GenericFormat::BestAudio)))
            .unwrap(),
        download_dir: PathBuf::from("/data/videos"),
        filename_template: FilenameTemplate::new(vec![
            Part::Token(Token::Id),
            Part::Literal(" 5% ".into()),
            Part::Token(Token::UploadDate),
        ]),
        theme: Theme::Dark,
        log_level: LogLevel::Debug,
    };
    open(&path).save_settings(&saved).unwrap();
    assert_eq!(open(&path).load_settings().unwrap(), Some(saved));
}

#[test]
fn saving_settings_twice_keeps_the_latest() {
    let dir = tempfile::tempdir().unwrap();
    let store = open(&dir.path().join("store.sqlite"));
    store
        .save_settings(&Settings::initial("/a".into()))
        .unwrap();
    let mut latest = Settings::initial("/b".into());
    latest.theme = Theme::Light;
    store.save_settings(&latest).unwrap();
    assert_eq!(store.load_settings().unwrap(), Some(latest));
}

#[test]
fn window_size_round_trip_across_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("store.sqlite");
    let size = WindowSize {
        width: 1234.5,
        height: 801.0,
    };
    open(&path).save_window_size(size).unwrap();
    assert_eq!(open(&path).load_window_size().unwrap(), Some(size));
}
