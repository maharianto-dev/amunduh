//! E2E for the Filename Template builder (issue #7).
use std::path::{Path, PathBuf};
use std::rc::Rc;

use amunduh_app::{AppContext, SettingsEnv, app_with};
use amunduh_core::filename_template::{FilenameTemplate, Part, Token};
use amunduh_core::settings::Settings;
use amunduh_core::store::Store;
use amunduh_core::window::DEFAULT_WINDOW_SIZE;
use freya::prelude::*;
use freya_testing::TestingNode;
use freya_testing::prelude::*;

use super::support::{
    click_label, label_center, label_exists, launch_app_with, no_tools, settings_env,
};

const EMPTY_MESSAGE: &str = "Add at least one Token or some text.";
const INITIAL_PREVIEW: &str = "Preview: Sample Video [dQw4w9WgXcQ].mp4";

/// Launches the app (on the Downloads page) with `env`.
fn launch(env: SettingsEnv) -> TestingRunner {
    let ctx = AppContext::new(Vec::new(), DEFAULT_WINDOW_SIZE, no_tools(), env);
    launch_app_with(move || app_with(ctx.clone()))
}

/// Opens (or reopens) the test database in `dir`.
fn open_store(dir: &Path) -> Rc<Store> {
    Rc::new(Store::open(&dir.join("db.sqlite")).expect("opening the test store"))
}

fn node_center(node: &TestingNode) -> (f64, f64) {
    let area = node.layout().area;
    (
        area.min_x() as f64 + area.size.width as f64 / 2.0,
        area.min_y() as f64 + area.size.height as f64 / 2.0,
    )
}

/// Clicks the `n`th (0-based, in tree order) label whose text is exactly `text`.
fn click_nth_label(test: &mut TestingRunner, text: &str, n: usize) {
    let nodes = test.find_many(|node, element| {
        Label::try_downcast(element)
            .filter(|l| l.text == text)
            .map(|_| node)
    });
    let node = nodes
        .get(n)
        .unwrap_or_else(|| panic!("label `{text}` #{n} not found"));
    let point = node_center(node);
    test.click_cursor(point);
    test.sync_and_update();
}

/// Clicks (focuses) the Input showing `placeholder`.
fn click_placeholder(test: &mut TestingRunner, placeholder: &str) {
    let node = test
        .find(|node, element| {
            Paragraph::try_downcast(element)
                .filter(|p| p.spans.iter().any(|s| s.text == placeholder))
                .map(|_| node)
        })
        .unwrap_or_else(|| panic!("input with placeholder `{placeholder}` not found"));
    test.click_cursor(node_center(&node));
    test.sync_and_update();
}

/// Drags the chip labelled `from` and drops it on the chip labelled `onto`.
fn drag_chip(test: &mut TestingRunner, from: &str, onto: &str) {
    let start = label_center(test, from);
    let end = label_center(test, onto);
    test.press_cursor(start);
    for step in 1..=5 {
        let t = f64::from(step) / 5.0;
        test.move_cursor((
            start.0 + (end.0 - start.0) * t,
            start.1 + (end.1 - start.1) * t,
        ));
    }
    test.release_cursor(end);
    test.sync_and_update();
}

#[test]
fn builder_adds_reorders_and_removes_parts_with_live_preview() {
    let (env, _probe) = settings_env(
        Settings::initial(PathBuf::from("/tmp/amunduh-e2e")),
        None,
        None,
    );
    let mut test = launch(env);
    assert!(label_exists(&test, INITIAL_PREVIEW));

    click_label(&mut test, "+ channel");
    assert!(label_exists(
        &test,
        "Preview: Sample Video [dQw4w9WgXcQ]Sample Channel.mp4"
    ));

    click_label(&mut test, "+ Text");
    click_placeholder(&mut test, "text");
    test.write_text("_");
    assert!(label_exists(
        &test,
        "Preview: Sample Video [dQw4w9WgXcQ]Sample Channel_.mp4"
    ));

    drag_chip(&mut test, "channel", "title");
    assert!(label_exists(
        &test,
        "Preview: Sample ChannelSample Video [dQw4w9WgXcQ]_.mp4"
    ));

    click_nth_label(&mut test, "×", 0);
    assert!(label_exists(
        &test,
        "Preview: Sample Video [dQw4w9WgXcQ]_.mp4"
    ));

    for _ in 0..5 {
        click_nth_label(&mut test, "×", 0);
    }
    assert!(label_exists(&test, EMPTY_MESSAGE));
    assert!(
        label_exists(&test, ".ext"),
        "the extension can't be removed"
    );
}

#[test]
fn downloads_override_starts_from_the_default_template() {
    let mut settings = Settings::initial(PathBuf::from("/tmp/amunduh-e2e"));
    settings.filename_template = FilenameTemplate::new(vec![
        Part::Token(Token::Channel),
        Part::Literal(" - ".into()),
        Part::Token(Token::UploadDate),
    ]);
    let (env, _probe) = settings_env(settings, None, None);
    let test = launch(env);
    assert!(label_exists(
        &test,
        "Preview: Sample Channel - 20240131.mp4"
    ));
}

#[test]
fn settings_template_is_saved_and_restored() {
    let dir = tempfile::tempdir().unwrap();
    let initial = Settings::initial(dir.path().join("Downloads"));
    let (env, _probe) = settings_env(initial, Some(open_store(dir.path())), None);
    let mut test = launch(env);
    click_label(&mut test, "Settings");
    click_label(&mut test, "+ channel");
    drop(test);

    let store = open_store(dir.path());
    let saved = store.load_settings().unwrap().expect("settings were saved");
    assert_eq!(
        saved.filename_template.to_ytdlp(),
        "%(title)s [%(id)s]%(channel)s.%(ext)s"
    );

    let (env, _probe) = settings_env(saved, Some(store), None);
    let mut test = launch(env);
    click_label(&mut test, "Settings");
    assert!(label_exists(
        &test,
        "Preview: Sample Video [dQw4w9WgXcQ]Sample Channel.mp4"
    ));
}

#[test]
fn emptied_settings_template_is_not_saved() {
    let dir = tempfile::tempdir().unwrap();
    let store = open_store(dir.path());
    let (env, _probe) = settings_env(
        Settings::initial(dir.path().join("Downloads")),
        Some(Rc::clone(&store)),
        None,
    );
    let mut test = launch(env);
    click_label(&mut test, "Settings");
    for _ in 0..4 {
        click_nth_label(&mut test, "×", 0);
    }
    assert!(label_exists(&test, EMPTY_MESSAGE));
    let saved = store
        .load_settings()
        .unwrap()
        .expect("earlier edits were saved");
    assert_eq!(
        saved.filename_template.to_ytdlp(),
        "].%(ext)s",
        "the last usable template is kept"
    );
}
