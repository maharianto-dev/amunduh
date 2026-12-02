/// E2E tests for the Format Choice dropdowns on the Downloads page (spec §4):
/// a Combined Format clears Audio, and without ffmpeg Merging choices can't be picked.
use std::time::Duration;

use amunduh_app::{AppContext, app_with};
use amunduh_core::window::DEFAULT_WINDOW_SIZE;
use freya_testing::TestingRunner;

use super::fake_tools::FakeTools;
use super::support::{label_center, label_exists, launch_tall_app_with, no_settings};
use super::video_entry::{enter_video, wait_for_label};

const METADATA_FIXTURE: &str = include_str!("fixtures/ytdlp-J-jNQXAC9IVRw.json");
const COMBINED: &str = "240p · avc1 + mp4a · 0.6 MB";
const MERGING_HINT: &str = "Choices that need merging are turned off until ffmpeg is set up.";

/// Launches a tall window (the dropdown lists open below the metadata card) with the video loaded.
fn launch_with_video(tools: FakeTools) -> (TestingRunner, FakeTools) {
    let ctx = AppContext::new(Vec::new(), DEFAULT_WINDOW_SIZE, tools.env(), no_settings());
    let mut test = launch_tall_app_with(move || app_with(ctx.clone()));
    enter_video(&mut test, "jNQXAC9IVRw");
    assert!(wait_for_label(&mut test, "Me at the zoo"));
    (test, tools)
}

/// Clicks the label `text` and lets the dropdown open/close animation settle.
fn click(test: &mut TestingRunner, text: &str) {
    let point = label_center(test, text);
    test.click_cursor(point);
    test.sync_and_update();
    test.poll(Duration::from_millis(50), Duration::from_millis(300));
}

#[test]
fn combined_format_sets_audio_to_none() {
    let (mut test, _tools) = launch_with_video(
        FakeTools::new()
            .with_tool("yt-dlp", "2026.11.01")
            .with_tool("ffmpeg", "7.1")
            .with_metadata("yt-dlp", METADATA_FIXTURE, "", "0"),
    );
    assert!(label_exists(&test, "Best audio"));

    click(&mut test, "Best video");
    assert!(wait_for_label(&mut test, COMBINED));
    click(&mut test, COMBINED);

    assert!(label_exists(&test, COMBINED));
    assert!(label_exists(&test, "None"));
    assert!(!label_exists(&test, "Best audio"));
}

#[test]
fn merging_choices_are_disabled_without_ffmpeg() {
    let (mut test, _tools) = launch_with_video(
        FakeTools::new()
            .with_tool("yt-dlp", "2026.11.01")
            .with_metadata("yt-dlp", METADATA_FIXTURE, "", "0"),
    );
    assert!(label_exists(&test, "Best combined"));
    assert!(label_exists(&test, MERGING_HINT));

    // Audio starts at "None"; Best audio would need Merging with Best combined video.
    click(&mut test, "None");
    assert!(wait_for_label(&mut test, "Best audio"));
    click(&mut test, "Best audio");
    assert!(!label_exists(&test, "Best audio"));
    assert!(label_exists(&test, "Best combined"));

    click(&mut test, "Open Settings");
    assert!(wait_for_label(&mut test, "Defaults"));
}
