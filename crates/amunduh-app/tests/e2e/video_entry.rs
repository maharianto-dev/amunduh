/// E2E tests for entering a video on the Downloads page with a fake yt-dlp:
/// a valid URL shows the video metadata card, a yt-dlp failure shows its
/// `ERROR:` message inline, and invalid input shows an inline error without
/// fetching anything.
use std::time::Duration;

use amunduh_app::{AppContext, app_with};
use amunduh_core::window::DEFAULT_WINDOW_SIZE;
use freya_testing::TestingRunner;

use super::fake_tools::FakeTools;
use super::support::{label_center, label_exists, launch_app_with, no_settings};

const METADATA_FIXTURE: &str = include_str!("fixtures/ytdlp-J-jNQXAC9IVRw.json");

const INVALID_INPUT_ERROR: &str = "Enter a YouTube video link or an 11-character video ID.";

/// Launches the app with the given fake tools, keeping `tools` (and its temp
/// dir) alive for the whole test.
fn launch_with_tools(tools: FakeTools) -> (TestingRunner, FakeTools) {
    let ctx = AppContext::new(Vec::new(), DEFAULT_WINDOW_SIZE, tools.env(), no_settings());
    (launch_app_with(move || app_with(ctx.clone())), tools)
}

/// Types `input` into the URL field and presses Fetch.
pub(super) fn enter_video(test: &mut TestingRunner, input: &str) {
    let (x, y) = label_center(test, "Fetch");
    test.click_cursor((x - 200., y)); // focus the input left of the button
    test.sync_and_update();
    test.write_text(input);
    let (x, y) = label_center(test, "Fetch");
    test.click_cursor((x, y));
    test.sync_and_update();
}

/// Polls until a label `text` exists or 10 s pass; returns whether it appeared.
pub(super) fn wait_for_label(test: &mut TestingRunner, text: &str) -> bool {
    for _ in 0..200 {
        if label_exists(test, text) {
            return true;
        }
        test.poll(Duration::from_millis(50), Duration::from_millis(50));
    }
    label_exists(test, text)
}

#[test]
fn valid_url_shows_video_metadata_card() {
    let (mut test, _tools) = launch_with_tools(
        FakeTools::new()
            .with_tool("yt-dlp", "2026.11.01")
            .with_tool("ffmpeg", "7.1")
            .with_metadata("yt-dlp", METADATA_FIXTURE, "", "0"),
    );

    enter_video(&mut test, "https://youtu.be/jNQXAC9IVRw?si=abc");

    assert!(wait_for_label(&mut test, "Me at the zoo"));
    assert!(label_exists(&test, "jawed"));
    assert!(label_exists(&test, "0:19"));
}

#[test]
fn fetch_failure_shows_yt_dlp_message() {
    let stderr = "WARNING: something\nERROR: [youtube] jNQXAC9IVRw: Private video. Sign in if you've been granted access to this video\n";
    let (mut test, _tools) = launch_with_tools(
        FakeTools::new()
            .with_tool("yt-dlp", "2026.11.01")
            .with_tool("ffmpeg", "7.1")
            .with_metadata("yt-dlp", "", stderr, "1"),
    );

    enter_video(&mut test, "jNQXAC9IVRw");

    assert!(wait_for_label(
        &mut test,
        "ERROR: [youtube] jNQXAC9IVRw: Private video. Sign in if you've been granted access to this video"
    ));
    assert!(!label_exists(&test, "Me at the zoo"));
}

#[test]
fn invalid_input_shows_error_and_fetches_nothing() {
    // The metadata scenario is the success fixture, so any fetch would show
    // the card; the invalid input must prevent the fetch entirely.
    let (mut test, _tools) = launch_with_tools(
        FakeTools::new()
            .with_tool("yt-dlp", "2026.11.01")
            .with_tool("ffmpeg", "7.1")
            .with_metadata("yt-dlp", METADATA_FIXTURE, "", "0"),
    );

    enter_video(&mut test, "https://www.youtube.com/playlist?list=PL123");

    assert!(label_exists(&test, INVALID_INPUT_ERROR));
    test.poll(Duration::from_millis(50), Duration::from_millis(1500));
    assert!(label_exists(&test, INVALID_INPUT_ERROR));
    assert!(!label_exists(&test, "Fetching video details…"));
    assert!(!label_exists(&test, "Me at the zoo"));
}
