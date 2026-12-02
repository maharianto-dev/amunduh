use amunduh_app::startup::start_in;
use amunduh_core::default_format::DefaultFormat;
use amunduh_core::download::{DownloadState, NewDownload};
use amunduh_core::format::FormatChoice;
use amunduh_core::paths::AppDirs;
use amunduh_core::settings::{LogLevel, Theme};
use amunduh_core::window::WindowSize;

#[test]
fn window_size_is_restored_after_restart() {
    let home = tempfile::tempdir().unwrap();
    let dirs = AppDirs::under_home(home.path());

    // First launch: save a non-default window size.
    let first = start_in(&dirs);
    first
        .store
        .as_ref()
        .unwrap()
        .save_window_size(WindowSize {
            width: 1300.0,
            height: 850.0,
        })
        .unwrap();
    drop(first);

    // Second launch in the same process can't install logging again, so this
    // test only checks the window size (don't assert `problems` is empty).
    let second = start_in(&dirs);
    assert_eq!(
        second.window_size,
        WindowSize {
            width: 1300.0,
            height: 850.0
        }
    );
}

#[test]
fn changed_settings_are_restored_after_restart() {
    let home = tempfile::tempdir().unwrap();
    let dirs = AppDirs::under_home(home.path());

    let first = start_in(&dirs);
    let mut changed = first.settings.clone();
    changed.format = DefaultFormat::AudioOnly.to_choice();
    changed.download_dir = home.path().join("Videos");
    changed.theme = Theme::Dark;
    changed.log_level = LogLevel::Debug;
    first
        .store
        .as_ref()
        .unwrap()
        .save_settings(&changed)
        .unwrap();
    drop(first);

    let second = start_in(&dirs);
    assert_eq!(second.settings, changed);
}

#[test]
fn downloading_download_is_queued_after_restart() {
    let home = tempfile::tempdir().unwrap();
    let dirs = AppDirs::under_home(home.path());

    let first = start_in(&dirs);
    let new = NewDownload {
        video_id: "jNQXAC9IVRw".into(),
        title: "Me at the zoo".into(),
        channel: "jawed".into(),
        duration_secs: None,
        thumbnail_url: None,
        format_choice: FormatChoice::best_video_and_audio(),
        download_dir: home.path().to_path_buf(),
        filename_template: "%(title)s.%(ext)s".into(),
    };
    let added = first.store.as_ref().unwrap().add_download(&new, 1).unwrap();
    let mut downloading = added.clone();
    downloading.state = DownloadState::Downloading;
    first
        .store
        .as_ref()
        .unwrap()
        .update_download(&downloading)
        .unwrap();
    drop(first);

    let second = start_in(&dirs);
    let restored = second
        .store
        .as_ref()
        .unwrap()
        .download(added.id)
        .unwrap()
        .unwrap();
    assert_eq!(restored.state, DownloadState::Queued);
}
