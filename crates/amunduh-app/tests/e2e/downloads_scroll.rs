//! E2E: the Downloads page scrolls, so Queue rows below the window can be reached (spec §2).

use std::rc::Rc;
use std::time::Duration;

use amunduh_app::{AppContext, app_with};
use amunduh_core::download::{NewDownload, now_ms};
use amunduh_core::format::FormatChoice;
use amunduh_core::settings::Settings;
use amunduh_core::window::DEFAULT_WINDOW_SIZE;
use freya::prelude::*;
use freya_testing::prelude::*;

use super::fake_tools::FakeTools;
use super::support::{label_center, launch_app_with, settings_env};
use super::video_entry::wait_for_label;

/// The center of the last "Remove" button label on the page.
fn last_remove(test: &TestingRunner) -> (f64, f64) {
    let nodes = test.find_many(|node, element| {
        Label::try_downcast(element)
            .filter(|l| l.text == "Remove")
            .map(|_| node)
    });
    let area = nodes.last().expect("a Remove button").layout().area;
    (
        area.min_x() as f64 + area.size.width as f64 / 2.0,
        area.min_y() as f64 + area.size.height as f64 / 2.0,
    )
}

#[test]
fn queue_rows_below_the_window_can_be_scrolled_to() {
    let dir = tempfile::tempdir().unwrap();
    let tools = FakeTools::new()
        .with_tool("yt-dlp", "2026.11.01")
        .with_tool("ffmpeg", "7.1");
    let store = tools.store();
    for n in 1..=8 {
        let new = NewDownload {
            video_id: format!("video{n:06}"),
            title: format!("Video {n}"),
            channel: "Channel".into(),
            duration_secs: None,
            thumbnail_url: None,
            format_choice: FormatChoice::best_video_and_audio(),
            download_dir: dir.path().to_path_buf(),
            filename_template: "%(title)s.%(ext)s".into(),
        };
        store.add_download(&new, now_ms()).unwrap();
    }
    let (settings, _probe) = settings_env(Settings::initial(dir.path().to_path_buf()), None, None);
    let ctx = AppContext::new(
        Vec::new(),
        DEFAULT_WINDOW_SIZE,
        tools.env_with_store(Rc::clone(&store), None),
        settings,
    );
    let mut test = launch_app_with(move || app_with(ctx.clone()));
    assert!(wait_for_label(&mut test, "Video 8"));
    assert!(
        label_center(&test, "Video 8").1 > 700.0,
        "the last row should start below the 700 px window"
    );

    for _ in 0..20 {
        if last_remove(&test).1 < 650.0 {
            break;
        }
        // Over the Queue card's rows area, which scrolls on its own.
        test.scroll((500.0, 600.0), (0.0, -100.0));
        test.sync_and_update();
    }
    let point = last_remove(&test);
    assert!(
        point.1 < 700.0,
        "Remove of the last row is still below the window"
    );
    test.click_cursor(point);
    test.sync_and_update();
    test.poll(Duration::from_millis(50), Duration::from_millis(200));

    let titles: Vec<String> = store
        .list_downloads()
        .unwrap()
        .into_iter()
        .map(|d| d.title)
        .collect();
    assert_eq!(titles.len(), 7);
    assert!(!titles.contains(&"Video 8".to_string()));
}
