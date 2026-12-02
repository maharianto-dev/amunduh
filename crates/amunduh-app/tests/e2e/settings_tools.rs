use amunduh_app::{AppContext, app_with};
use amunduh_core::tools::Tool;
use amunduh_core::window::DEFAULT_WINDOW_SIZE;
use freya_testing::TestingRunner;

use super::fake_tools::FakeTools;
use super::support::{label_center, label_containing, label_exists, launch_app_with, no_settings};

fn open_settings(test: &mut TestingRunner) {
    let (x, y) = label_center(test, "Settings");
    test.click_cursor((x, y));
    test.sync_and_update();
}

#[test]
fn settings_shows_tool_path_version_and_source() {
    let tools = FakeTools::new().with_tool("yt-dlp", "2026.11.01");
    let ctx = AppContext::new(Vec::new(), DEFAULT_WINDOW_SIZE, tools.env(), no_settings());
    let mut test = launch_app_with(move || app_with(ctx.clone()));

    open_settings(&mut test);

    let path = tools.bin_path("yt-dlp").display().to_string();
    assert!(label_exists(&test, &path));
    assert!(label_exists(&test, "2026.11.01 · Found automatically"));
    assert!(label_exists(&test, "Not found on this computer."));
}

#[test]
fn choosing_an_invalid_binary_shows_error_and_keeps_previous_value() {
    let tools = FakeTools::new().with_tool("yt-dlp", "2026.11.01");
    let broken = tools.broken_tool("yt-dlp");
    let ctx = AppContext::new(
        Vec::new(),
        DEFAULT_WINDOW_SIZE,
        tools.env_picking(broken),
        no_settings(),
    );
    let mut test = launch_app_with(move || app_with(ctx.clone()));

    open_settings(&mut test);

    // Click the first "Choose…" button (the yt-dlp row).
    let (x, y) = label_center(&test, "Choose…");
    test.click_cursor((x, y));
    test.sync_and_update();

    assert!(label_containing(&test, "boom: not a real tool"));
    // The previous values are still shown.
    let path = tools.bin_path("yt-dlp").display().to_string();
    assert!(label_exists(&test, &path));
    assert!(label_exists(&test, "2026.11.01 · Found automatically"));
}

#[test]
fn valid_choice_is_saved_and_survives_restart() {
    let tools = FakeTools::new().with_tool("yt-dlp", "2026.11.01");
    let chosen = tools.spare_tool("yt-dlp", "2027.01.01");
    let ctx = AppContext::new(
        Vec::new(),
        DEFAULT_WINDOW_SIZE,
        tools.env_with_store(tools.store(), Some(chosen.clone())),
        no_settings(),
    );
    let mut test = launch_app_with(move || app_with(ctx.clone()));

    open_settings(&mut test);

    // Click the first "Choose…" button (the yt-dlp row).
    let (x, y) = label_center(&test, "Choose…");
    test.click_cursor((x, y));
    test.sync_and_update();

    assert!(label_exists(&test, "2027.01.01 · Set by you"));
    assert_eq!(
        tools.store().load_tool_path(Tool::YtDlp).unwrap(),
        Some(chosen.clone())
    );

    // Restart: a fresh runner with the same Store, picker cancelled.
    drop(test);
    let ctx = AppContext::new(
        Vec::new(),
        DEFAULT_WINDOW_SIZE,
        tools.env_with_store(tools.store(), None),
        no_settings(),
    );
    let mut test = launch_app_with(move || app_with(ctx.clone()));

    open_settings(&mut test);

    assert!(label_exists(&test, "2027.01.01 · Set by you"));
}

#[test]
fn invalid_choice_is_not_saved() {
    let tools = FakeTools::new().with_tool("yt-dlp", "2026.11.01");
    let broken = tools.broken_tool("yt-dlp");
    let ctx = AppContext::new(
        Vec::new(),
        DEFAULT_WINDOW_SIZE,
        tools.env_with_store(tools.store(), Some(broken)),
        no_settings(),
    );
    let mut test = launch_app_with(move || app_with(ctx.clone()));

    open_settings(&mut test);

    // Click the first "Choose…" button (the yt-dlp row).
    let (x, y) = label_center(&test, "Choose…");
    test.click_cursor((x, y));
    test.sync_and_update();

    assert!(label_containing(&test, "boom: not a real tool"));
    assert_eq!(tools.store().load_tool_path(Tool::YtDlp).unwrap(), None);
}

#[test]
fn use_auto_detect_forgets_the_chosen_path() {
    let tools = FakeTools::new().with_tool("yt-dlp", "2026.11.01");
    let spare = tools.spare_tool("yt-dlp", "2027.01.01");
    tools.store().save_tool_path(Tool::YtDlp, &spare).unwrap();
    let ctx = AppContext::new(
        Vec::new(),
        DEFAULT_WINDOW_SIZE,
        tools.env_with_store(tools.store(), None),
        no_settings(),
    );
    let mut test = launch_app_with(move || app_with(ctx.clone()));

    open_settings(&mut test);

    assert!(label_exists(&test, "2027.01.01 · Set by you"));

    // Click the yt-dlp row's "Use Auto-Detect" button.
    let (x, y) = label_center(&test, "Use Auto-Detect");
    test.click_cursor((x, y));
    test.sync_and_update();

    assert!(label_exists(&test, "2026.11.01 · Found automatically"));
    assert_eq!(tools.store().load_tool_path(Tool::YtDlp).unwrap(), None);
}

#[test]
fn choice_error_clears_after_redetect() {
    let tools = FakeTools::new().with_tool("yt-dlp", "2026.11.01");
    let broken = tools.broken_tool("yt-dlp");
    let ctx = AppContext::new(
        Vec::new(),
        DEFAULT_WINDOW_SIZE,
        tools.env_picking(broken),
        no_settings(),
    );
    let mut test = launch_app_with(move || app_with(ctx.clone()));

    open_settings(&mut test);

    // Click the first "Choose…" button (the yt-dlp row).
    let (x, y) = label_center(&test, "Choose…");
    test.click_cursor((x, y));
    test.sync_and_update();

    assert!(label_containing(&test, "boom: not a real tool"));

    // Re-detect clears the failed choice's error.
    let (x, y) = label_center(&test, "Re-detect");
    test.click_cursor((x, y));
    test.sync_and_update();

    assert!(!label_containing(&test, "boom: not a real tool"));
}

#[test]
fn redetect_finds_a_tool_added_after_startup() {
    let tools = FakeTools::new();
    let ctx = AppContext::new(Vec::new(), DEFAULT_WINDOW_SIZE, tools.env(), no_settings());
    let mut test = launch_app_with(move || app_with(ctx.clone()));

    open_settings(&mut test);

    // Both rows start missing.
    assert!(label_exists(&test, "Not found on this computer."));

    tools.add_tool("ffmpeg", "ffmpeg version 7.1");
    let (x, y) = label_center(&test, "Re-detect");
    test.click_cursor((x, y));
    test.sync_and_update();

    assert!(label_exists(
        &test,
        "ffmpeg version 7.1 · Found automatically"
    ));
}
