//! E2E tests for running a Download with Download now (spec §6), against the fake yt-dlp.

use std::path::Path;
use std::rc::Rc;
use std::time::Duration;

use amunduh_app::{AppContext, QuitGuard, app_with};
use amunduh_core::download::DownloadState;
use amunduh_core::settings::Settings;
use amunduh_core::store::Store;
use amunduh_core::window::DEFAULT_WINDOW_SIZE;
use freya::prelude::CloseDecision;
use freya_testing::TestingRunner;

use super::fake_tools::FakeTools;
use super::support::{label_center, label_exists, launch_tall_app_with, settings_env};
use super::video_entry::{enter_video, wait_for_label};

const METADATA_FIXTURE: &str = include_str!("fixtures/ytdlp-J-jNQXAC9IVRw.json");
const TITLE: &str = "Me at the zoo";
const ERROR_LINE: &str = "ERROR: [youtube] jNQXAC9IVRw: Requested format is not available. Use --list-formats for a list of available formats";
const QUIT_PROMPT: &str = "A download is in progress. Quit and cancel it?";

/// A running app with the video loaded, its Store, and the quit guard.
pub(super) struct Harness {
    pub(super) test: TestingRunner,
    pub(super) store: Rc<Store>,
    pub(super) quit_guard: QuitGuard,
    pub(super) tools: FakeTools,
}

/// Fake yt-dlp + ffmpeg whose download replays `stdout`/`stderr`/`exit_code`; Downloads go to `download_dir`.
pub(super) fn launch(
    download_dir: &Path,
    stdout: &str,
    stderr: &str,
    exit_code: &str,
    delay_ms: Option<u64>,
) -> Harness {
    let tools = FakeTools::new()
        .with_tool("yt-dlp", "2026.11.01")
        .with_tool("ffmpeg", "7.1")
        .with_metadata("yt-dlp", METADATA_FIXTURE, "", "0")
        .with_download("yt-dlp", stdout, stderr, exit_code, delay_ms);
    let store = tools.store();
    let (settings, _probe) =
        settings_env(Settings::initial(download_dir.to_path_buf()), None, None);
    let ctx = AppContext::new(
        Vec::new(),
        DEFAULT_WINDOW_SIZE,
        tools.env_with_store(Rc::clone(&store), None),
        settings,
    );
    let quit_guard = ctx.quit_guard();
    let mut test = launch_tall_app_with(move || app_with(ctx.clone()));
    enter_video(&mut test, "jNQXAC9IVRw");
    assert!(wait_for_label(&mut test, TITLE));
    Harness {
        test,
        store,
        quit_guard,
        tools,
    }
}

pub(super) fn click(test: &mut TestingRunner, text: &str) {
    let point = label_center(test, text);
    test.click_cursor(point);
    test.sync_and_update();
    test.poll(Duration::from_millis(50), Duration::from_millis(100));
}

/// Polls until the first Download in `store` is in `state`, or 10 s pass; returns whether it got there.
pub(super) fn wait_for_state(
    test: &mut TestingRunner,
    store: &Store,
    state: DownloadState,
) -> bool {
    for _ in 0..200 {
        if store
            .list_downloads()
            .unwrap()
            .first()
            .is_some_and(|d| d.state == state)
        {
            return true;
        }
        test.poll(Duration::from_millis(50), Duration::from_millis(50));
    }
    false
}

/// stdout of a successful video+audio download whose final file is in `dir`.
pub(super) fn success_stdout(dir: &Path) -> String {
    let video = dir.join("Me at the zoo [jNQXAC9IVRw].f395.mp4");
    let audio = dir.join("Me at the zoo [jNQXAC9IVRw].f251.webm");
    let merged = dir.join("Me at the zoo [jNQXAC9IVRw].webm");
    format!(
        "[download] Destination: {}\namunduh-progress downloading 100 200 NA 1000.0 1\namunduh-progress finished 200 200 NA 1000.0 NA\n[download] Destination: {}\namunduh-progress finished 50 50 NA 500.0 NA\n[Merger] Merging formats into \"{}\"\namunduh-filepath {}\n",
        video.display(),
        audio.display(),
        merged.display(),
        merged.display()
    )
}

/// stdout that keeps a download running: a Destination line plus 50 slow progress lines.
fn slow_stdout(dir: &Path) -> String {
    let mut out = format!("[download] Destination: {}\n", dir.join("a.mp4").display());
    for _ in 0..50 {
        out.push_str("amunduh-progress downloading 1 100 NA 10.0 9\n");
    }
    out
}

#[test]
fn download_now_finishes_done_and_saves_the_path() {
    let dir = tempfile::tempdir().unwrap();
    let mut h = launch(dir.path(), &success_stdout(dir.path()), "", "0", None);
    click(&mut h.test, "Download now");
    assert!(wait_for_state(&mut h.test, &h.store, DownloadState::Done));
    let merged = dir.path().join("Me at the zoo [jNQXAC9IVRw].webm");
    click(&mut h.test, "Done");
    assert!(label_exists(
        &h.test,
        &format!("Saved to {}", merged.display())
    ));
    let downloads = h.store.list_downloads().unwrap();
    assert_eq!(downloads.len(), 1);
    assert_eq!(downloads[0].state, DownloadState::Done);
    assert_eq!(downloads[0].output_path, Some(merged));
}

#[test]
fn ytdlp_error_fails_with_its_message() {
    let dir = tempfile::tempdir().unwrap();
    let mut h = launch(dir.path(), "", &format!("{ERROR_LINE}\n"), "1", None);
    click(&mut h.test, "Download now");
    assert!(wait_for_state(&mut h.test, &h.store, DownloadState::Failed));
    assert!(label_exists(&h.test, ERROR_LINE));
    let downloads = h.store.list_downloads().unwrap();
    assert_eq!(downloads.len(), 1);
    assert_eq!(downloads[0].state, DownloadState::Failed);
    assert_eq!(downloads[0].error_message, Some(ERROR_LINE.to_string()));
}

#[test]
fn cancel_stops_the_download() {
    let dir = tempfile::tempdir().unwrap();
    let mut h = launch(dir.path(), &slow_stdout(dir.path()), "", "0", Some(200));
    click(&mut h.test, "Download now");
    assert!(wait_for_label(&mut h.test, "Downloading Video"));
    click(&mut h.test, "Cancel");
    assert!(wait_for_state(
        &mut h.test,
        &h.store,
        DownloadState::Cancelled
    ));
    let downloads = h.store.list_downloads().unwrap();
    assert_eq!(downloads.len(), 1);
    assert_eq!(downloads[0].state, DownloadState::Cancelled);
}

#[test]
fn missing_directory_fails() {
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join("missing");
    let mut h = launch(&missing, &success_stdout(dir.path()), "", "0", None);
    click(&mut h.test, "Download now");
    assert!(wait_for_label(&mut h.test, "Download directory not found"));
    assert!(wait_for_state(&mut h.test, &h.store, DownloadState::Failed));
    let downloads = h.store.list_downloads().unwrap();
    assert_eq!(downloads.len(), 1);
    assert_eq!(downloads[0].state, DownloadState::Failed);
}

#[test]
fn quit_during_download_asks_first() {
    let dir = tempfile::tempdir().unwrap();
    let mut h = launch(dir.path(), &slow_stdout(dir.path()), "", "0", Some(200));
    click(&mut h.test, "Download now");
    assert!(wait_for_label(&mut h.test, "Downloading Video"));
    assert!(matches!(
        h.quit_guard.on_close_requested(),
        CloseDecision::KeepOpen
    ));
    h.test.sync_and_update();
    assert!(wait_for_label(&mut h.test, QUIT_PROMPT));
    click(&mut h.test, "Keep downloading");
    h.test
        .poll(Duration::from_millis(50), Duration::from_millis(100));
    assert!(!label_exists(&h.test, QUIT_PROMPT));
    click(&mut h.test, "Cancel");
    assert!(wait_for_state(
        &mut h.test,
        &h.store,
        DownloadState::Cancelled
    ));
    assert!(matches!(
        h.quit_guard.on_close_requested(),
        CloseDecision::Close
    ));
}
