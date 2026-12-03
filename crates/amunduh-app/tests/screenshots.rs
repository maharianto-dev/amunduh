//! Renders the README screenshots into docs/screenshots/. Needs network for the thumbnail.
//! Run: cargo test -p amunduh-app --test screenshots -- --ignored
#![allow(dead_code)] // shared e2e helper modules are only partly used here

#[path = "e2e/fake_tools.rs"]
mod fake_tools;
#[path = "screenshots/harness.rs"]
mod harness;
#[path = "e2e/support.rs"]
mod support;

use std::time::Duration;

use harness::{
    TITLE, click, enter_video, launch, merged_path, out, rick_stdout, wait_for, wait_for_thumbnail,
};

#[test]
#[ignore = "writes README screenshots; needs network for the thumbnail"]
fn capture_readme_screenshots() {
    const URL: &str = "https://www.youtube.com/watch?v=dQw4w9WgXcQ";
    let dir = std::env::temp_dir().join("amunduh-readme").join("Videos");
    if dir.exists() {
        std::fs::remove_dir_all(&dir).unwrap();
    }
    std::fs::create_dir_all(&dir).unwrap();
    let stdout = rick_stdout(&dir);
    std::fs::write(merged_path(&dir), b"").unwrap();

    // a. Fetched downloads
    let (mut test, _tools) = launch(&dir, 1250., &stdout);
    enter_video(&mut test, URL);
    wait_for(&mut test, TITLE, 15);
    wait_for_thumbnail(&mut test);
    test.render_to_file(out("downloads-fetched.png"));

    // b. Format picker
    click(&mut test, "Best video");
    test.render_to_file(out("format-picker.png"));

    // c. Downloading
    let (mut test, _tools2) = launch(&dir, 1250., &stdout);
    enter_video(&mut test, URL);
    wait_for(&mut test, TITLE, 15);
    wait_for_thumbnail(&mut test);
    click(&mut test, "Download now");
    wait_for(&mut test, "Downloading Video", 10);
    test.poll(Duration::from_millis(50), Duration::from_secs(12));
    test.render_to_file(out("downloading.png"));

    // d. Done list
    wait_for(&mut test, "Nothing is downloading right now.", 60);
    click(&mut test, "Done");
    test.render_to_file(out("done-list.png"));

    // e. Settings
    let (mut test, _tools3) = launch(&dir, 850., &stdout);
    click(&mut test, "Settings");
    test.poll(Duration::from_millis(50), Duration::from_millis(600));
    test.render_to_file(out("settings.png"));
}
