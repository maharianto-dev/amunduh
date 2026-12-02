//! E2E tests for the Queue (spec §7), against the fake yt-dlp.

use std::path::Path;
use std::rc::Rc;
use std::time::Duration;

use amunduh_app::{AppContext, app_with};
use amunduh_core::download::{DownloadState, NewDownload, now_ms};
use amunduh_core::format::{FormatChoice, GenericFormat, Selection};
use amunduh_core::settings::Settings;
use amunduh_core::store::Store;
use amunduh_core::window::DEFAULT_WINDOW_SIZE;
use freya_testing::TestingRunner;

use super::download_run::{Harness, click, launch, success_stdout};
use super::fake_tools::FakeTools;
use super::support::{label_center, label_exists, launch_tall_app_with, settings_env};
use super::video_entry::wait_for_label;

const BOTH: &str = "Video: Best video · Audio: Best audio";
const VIDEO_ONLY: &str = "Video: Best video · Audio: None";
const COMBINED_ONLY: &str = "Video: Best combined · Audio: None";
const DUPLICATE: &str = "This video with the same format is already in the Queue.";
const WAITING: &str = "Queued · waiting its turn";
const EMPTY: &str = "The Queue is empty. Add a video with Add to Queue.";
const ERROR_LINE: &str = "ERROR: [youtube] jNQXAC9IVRw: Video unavailable";

use DownloadState::{Done, Downloading, Queued};

/// Picks `option` in the dropdown now showing `current`, letting the menu animation settle.
fn pick(test: &mut TestingRunner, current: &str, option: &str) {
    for text in [current, option] {
        assert!(wait_for_label(test, text));
        let point = label_center(test, text);
        test.click_cursor(point);
        test.sync_and_update();
        test.poll(Duration::from_millis(50), Duration::from_millis(300));
    }
}

/// Adds the loaded video three times, each with another Format Choice.
fn add_three(test: &mut TestingRunner) {
    click(test, "Add to Queue");
    assert!(wait_for_label(test, BOTH));
    pick(test, "Best audio", "None");
    click(test, "Add to Queue");
    assert!(wait_for_label(test, VIDEO_ONLY));
    pick(test, "Best video", "Best combined");
    click(test, "Add to Queue");
    assert!(wait_for_label(test, COMBINED_ONLY));
}

fn states(store: &Store) -> Vec<DownloadState> {
    store
        .list_downloads()
        .unwrap()
        .iter()
        .map(|d| d.state)
        .collect()
}

/// Waits up to 10 s for the stored Downloads to have `expected` states, oldest first.
fn wait_for_states(h: &mut Harness, expected: &[DownloadState]) -> bool {
    for _ in 0..200 {
        if states(&h.store) == expected {
            return true;
        }
        h.test
            .poll(Duration::from_millis(50), Duration::from_millis(50));
    }
    states(&h.store) == expected
}

fn failing(dir: &Path) -> Harness {
    launch(dir, "", &format!("{ERROR_LINE}\n"), "1", None)
}

#[test]
fn download_selected_runs_them_one_after_another() {
    let dir = tempfile::tempdir().unwrap();
    let mut h = launch(dir.path(), &success_stdout(dir.path()), "", "0", Some(150));
    add_three(&mut h.test);
    assert_eq!(states(&h.store), [Queued, Queued, Queued]);
    click(&mut h.test, BOTH);
    click(&mut h.test, VIDEO_ONLY);
    click(&mut h.test, "Download selected");
    assert!(wait_for_label(&mut h.test, "Downloading Video"));
    assert_eq!(states(&h.store), [Downloading, Queued, Queued]);
    assert!(label_exists(&h.test, WAITING));
    assert!(wait_for_states(&mut h, &[Done, Done, Queued]));
    assert!(wait_for_label(&mut h.test, COMBINED_ONLY));
    assert!(!label_exists(&h.test, BOTH));
}

#[test]
fn duplicate_is_not_added() {
    let dir = tempfile::tempdir().unwrap();
    let mut h = launch(dir.path(), &success_stdout(dir.path()), "", "0", None);
    click(&mut h.test, "Add to Queue");
    assert!(wait_for_label(&mut h.test, BOTH));
    click(&mut h.test, "Add to Queue");
    assert!(wait_for_label(&mut h.test, DUPLICATE));
    assert_eq!(states(&h.store), [Queued]);
}

#[test]
fn stop_queue_lets_the_running_one_finish() {
    let dir = tempfile::tempdir().unwrap();
    let mut h = launch(dir.path(), &success_stdout(dir.path()), "", "0", Some(300));
    click(&mut h.test, "Add to Queue");
    assert!(wait_for_label(&mut h.test, BOTH));
    pick(&mut h.test, "Best audio", "None");
    click(&mut h.test, "Add to Queue");
    assert!(wait_for_label(&mut h.test, VIDEO_ONLY));
    click(&mut h.test, "Download all");
    assert!(wait_for_label(&mut h.test, "Downloading Video"));
    assert!(label_exists(&h.test, WAITING));
    click(&mut h.test, "Stop queue");
    assert!(wait_for_states(&mut h, &[Done, Queued]));
    h.test
        .poll(Duration::from_millis(50), Duration::from_millis(1000));
    assert_eq!(states(&h.store), [Done, Queued]);
    assert!(!label_exists(&h.test, WAITING));
}

#[test]
fn retry_runs_a_failed_download_again() {
    let dir = tempfile::tempdir().unwrap();
    let mut h = failing(dir.path());
    click(&mut h.test, "Download now");
    assert!(wait_for_label(&mut h.test, "Failed: Me at the zoo"));
    assert!(wait_for_label(&mut h.test, "Retry"));
    h.tools
        .set_download("yt-dlp", &success_stdout(dir.path()), "", "0", None);
    click(&mut h.test, "Retry");
    assert!(wait_for_label(&mut h.test, "Done: Me at the zoo"));
    assert!(wait_for_states(&mut h, &[Done]));
    assert!(!label_exists(&h.test, "Retry"));
}

#[test]
fn remove_takes_a_failed_download_out() {
    let dir = tempfile::tempdir().unwrap();
    let mut h = failing(dir.path());
    click(&mut h.test, "Download now");
    assert!(wait_for_label(&mut h.test, "Failed: Me at the zoo"));
    click(&mut h.test, "Remove");
    assert!(wait_for_label(&mut h.test, EMPTY));
    assert!(states(&h.store).is_empty());
}

fn new_download(dir: &Path, format_choice: FormatChoice) -> NewDownload {
    NewDownload {
        video_id: "jNQXAC9IVRw".into(),
        title: "Me at the zoo".into(),
        channel: "jawed".into(),
        duration_secs: Some(19),
        thumbnail_url: None,
        format_choice,
        download_dir: dir.to_path_buf(),
        filename_template: "%(title)s [%(id)s].%(ext)s".into(),
    }
}

#[test]
fn queue_is_restored_after_restart() {
    let dir = tempfile::tempdir().unwrap();
    let tools = FakeTools::new()
        .with_tool("yt-dlp", "2026.11.01")
        .with_tool("ffmpeg", "7.1");
    let store = tools.store();
    store
        .add_download(
            &new_download(dir.path(), FormatChoice::best_video_and_audio()),
            now_ms(),
        )
        .unwrap();
    let video_only =
        FormatChoice::new(Some(Selection::Generic(GenericFormat::BestVideo)), None).unwrap();
    let mut failed = store
        .add_download(&new_download(dir.path(), video_only), now_ms())
        .unwrap();
    failed.state = DownloadState::Failed;
    failed.error_message = Some(ERROR_LINE.to_string());
    store.update_download(&failed).unwrap();

    let (settings, _probe) = settings_env(Settings::initial(dir.path().to_path_buf()), None, None);
    let ctx = AppContext::new(
        Vec::new(),
        DEFAULT_WINDOW_SIZE,
        tools.env_with_store(Rc::clone(&store), None),
        settings,
    );
    let mut test = launch_tall_app_with(move || app_with(ctx.clone()));
    assert!(wait_for_label(&mut test, BOTH));
    assert!(label_exists(&test, VIDEO_ONLY));
    assert!(label_exists(&test, "Queued"));
    assert!(label_exists(&test, "Failed"));
    assert!(label_exists(&test, ERROR_LINE));
    assert!(label_exists(&test, "Retry"));
}
