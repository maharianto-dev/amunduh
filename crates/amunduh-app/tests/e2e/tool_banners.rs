use amunduh_app::{AppContext, app_with};
use amunduh_core::window::DEFAULT_WINDOW_SIZE;

use super::fake_tools::FakeTools;
use super::support::{label_center, label_exists, launch_app_with, no_settings};

#[test]
fn missing_ytdlp_shows_blocking_banner_linking_to_settings() {
    let tools = FakeTools::new().with_tool("ffmpeg", "ffmpeg version 7.1");
    let ctx = AppContext::new(Vec::new(), DEFAULT_WINDOW_SIZE, tools.env(), no_settings());
    let mut test = launch_app_with(move || app_with(ctx.clone()));

    assert!(label_exists(
        &test,
        "yt-dlp isn't set up, so downloads are turned off."
    ));

    // The banner links to Settings.
    let (x, y) = label_center(&test, "Set up yt-dlp");
    test.click_cursor((x, y));
    test.sync_and_update();

    assert!(!label_exists(&test, "Your downloads will appear here."));
}

#[test]
fn missing_ffmpeg_shows_warning_banner() {
    let tools = FakeTools::new().with_tool("yt-dlp", "2026.11.01");
    let ctx = AppContext::new(Vec::new(), DEFAULT_WINDOW_SIZE, tools.env(), no_settings());
    let test = launch_app_with(move || app_with(ctx.clone()));

    assert!(label_exists(
        &test,
        "ffmpeg isn't set up, so formats that need merging are turned off."
    ));
    assert!(!label_exists(
        &test,
        "yt-dlp isn't set up, so downloads are turned off."
    ));
}

#[test]
fn no_banner_when_both_tools_are_ready() {
    let tools = FakeTools::new()
        .with_tool("yt-dlp", "2026.11.01")
        .with_tool("ffmpeg", "ffmpeg version 7.1");
    let ctx = AppContext::new(Vec::new(), DEFAULT_WINDOW_SIZE, tools.env(), no_settings());
    let test = launch_app_with(move || app_with(ctx.clone()));

    assert!(!label_exists(
        &test,
        "yt-dlp isn't set up, so downloads are turned off."
    ));
    assert!(!label_exists(
        &test,
        "ffmpeg isn't set up, so formats that need merging are turned off."
    ));
    assert!(label_exists(&test, "Your downloads will appear here."));
}
