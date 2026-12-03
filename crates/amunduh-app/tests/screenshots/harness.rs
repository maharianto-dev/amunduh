use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use amunduh_app::{AppContext, app_with};
use amunduh_core::settings::Settings;
use amunduh_core::window::DEFAULT_WINDOW_SIZE;
use freya::prelude::*;
use freya_testing::prelude::*;

use crate::fake_tools::FakeTools;
use crate::support::{label_center, label_exists, settings_env};

pub(crate) const METADATA: &str = include_str!("../e2e/fixtures/ytdlp-J-dQw4w9WgXcQ.json");
pub(crate) const TITLE: &str =
    "Rick Astley - Never Gonna Give You Up (Official Video) (4K Remaster)";

pub(crate) fn launch(dir: &Path, height: f32, download_stdout: &str) -> (TestingRunner, FakeTools) {
    let tools = FakeTools::new()
        .with_tool("yt-dlp", "2026.11.01")
        .with_tool("ffmpeg", "7.1")
        .with_metadata("yt-dlp", METADATA, "", "0")
        .with_download("yt-dlp", download_stdout, "", "0", Some(250));
    let store = tools.store();
    let (settings, probe) = settings_env(Settings::initial(dir.to_path_buf()), None, None);
    probe.os_dark.set(true);
    let ctx = AppContext::new(
        Vec::new(),
        DEFAULT_WINDOW_SIZE,
        tools.env_with_store(store, None),
        settings,
    );
    let mut test = TestingRunner::new(
        move || app_with(ctx.clone()),
        Size2D::new(1100., height),
        |_| {},
        1.0,
    )
    .0;
    test.sync_and_update();
    (test, tools)
}

pub(crate) fn enter_video(test: &mut TestingRunner, input: &str) {
    let (x, y) = label_center(test, "Fetch");
    test.click_cursor((x - 200., y));
    test.sync_and_update();
    test.write_text(input);
    let (x, y) = label_center(test, "Fetch");
    test.click_cursor((x, y));
    test.sync_and_update();
}

pub(crate) fn wait_for(test: &mut TestingRunner, text: &str, secs: u64) {
    for _ in 0..(secs * 20) {
        if label_exists(test, text) {
            return;
        }
        test.poll(Duration::from_millis(50), Duration::from_millis(50));
    }
    panic!("label `{text}` did not appear within {secs}s");
}

pub(crate) fn click(test: &mut TestingRunner, text: &str) {
    let p = label_center(test, text);
    test.click_cursor(p);
    test.sync_and_update();
    test.poll(Duration::from_millis(50), Duration::from_millis(300));
}

pub(crate) fn wait_for_thumbnail(test: &mut TestingRunner) {
    for _ in 0..400 {
        if !label_exists(test, "Loading…") {
            break;
        }
        test.poll(Duration::from_millis(50), Duration::from_millis(50));
    }
    assert!(!label_exists(test, "Loading…"), "thumbnail still loading");
    assert!(
        !label_exists(test, "No thumbnail"),
        "thumbnail failed to load"
    );
}

pub(crate) fn out(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/screenshots");
    fs::create_dir_all(&dir).unwrap();
    dir.join(name)
}

pub(crate) fn merged_path(dir: &Path) -> PathBuf {
    dir.join(format!("{TITLE} [dQw4w9WgXcQ].mkv"))
}

pub(crate) fn rick_stdout(dir: &Path) -> String {
    let video = dir.join(format!("{TITLE} [dQw4w9WgXcQ].f137.mp4"));
    let audio = dir.join(format!("{TITLE} [dQw4w9WgXcQ].f251.webm"));
    let merged = merged_path(dir);
    let mut out = String::new();
    writeln!(out, "[download] Destination: {}", video.display()).unwrap();
    for i in 0..80u64 {
        let speed =
            3_000_000.0 + 1_500_000.0 * (i as f64 * 0.35).sin() + (i % 7) as f64 * 120_000.0;
        let done = 80_911_999 * (i + 1) / 80;
        writeln!(
            out,
            "amunduh-progress downloading {done} 80911999 NA {speed:.1} {}",
            80 - i
        )
        .unwrap();
    }
    writeln!(
        out,
        "amunduh-progress finished 80911999 80911999 NA 3000000.0 NA"
    )
    .unwrap();
    writeln!(out, "[download] Destination: {}", audio.display()).unwrap();
    for i in 0..10u64 {
        let done = 3_433_755 * (i + 1) / 10;
        writeln!(
            out,
            "amunduh-progress downloading {done} 3433755 NA 2500000.0 {}",
            10 - i
        )
        .unwrap();
    }
    writeln!(
        out,
        "amunduh-progress finished 3433755 3433755 NA 2500000.0 NA"
    )
    .unwrap();
    writeln!(
        out,
        "[Merger] Merging formats into \"{}\"",
        merged.display()
    )
    .unwrap();
    writeln!(out, "amunduh-filepath {}", merged.display()).unwrap();
    out
}
