use std::ffi::OsString;
use std::rc::Rc;

use amunduh_app::ToolEnv;
use freya::prelude::*;
use freya_testing::TestingNode;
use freya_testing::prelude::*;

/// A ToolEnv with no Store and an empty search path, so Auto-Detect finds nothing.
pub(crate) fn no_tools() -> ToolEnv {
    ToolEnv::new(None, OsString::new(), Rc::new(|_| None))
}

/// Launches the given app function in a 1000x700 test window and syncs once.
pub(crate) fn launch_app_with<F, E>(app: F) -> TestingRunner
where
    F: Fn() -> E + 'static,
    E: IntoElement,
{
    let mut test = TestingRunner::new(app, Size2D::new(1000., 700.), |_| {}, 1.0).0;
    test.sync_and_update();
    test
}

/// Launches the app in a 1000x700 test window and syncs once.
pub(crate) fn launch_app() -> TestingRunner {
    launch_app_with(amunduh_app::app)
}

/// Finds the first label node whose text is exactly `text`.
pub(crate) fn find_label(test: &TestingRunner, text: &str) -> Option<TestingNode> {
    test.find(|node, element| {
        Label::try_downcast(element)
            .filter(|l| l.text == text)
            .map(|_| node)
    })
}

/// Returns the centre point of the first label with the given text.
pub(crate) fn label_center(test: &TestingRunner, text: &str) -> (f64, f64) {
    let node = find_label(test, text).unwrap_or_else(|| panic!("label `{text}` not found"));
    let area = node.layout().area;
    (
        area.min_x() as f64 + area.size.width as f64 / 2.0,
        area.min_y() as f64 + area.size.height as f64 / 2.0,
    )
}

/// Returns the top-left corner of the first label with the given text.
pub(crate) fn label_top_left(test: &TestingRunner, text: &str) -> (f64, f64) {
    let node = find_label(test, text).unwrap_or_else(|| panic!("label `{text}` not found"));
    let area = node.layout().area;
    (area.min_x() as f64, area.min_y() as f64)
}

/// Returns whether a label with the given text exists in the tree.
pub(crate) fn label_exists(test: &TestingRunner, text: &str) -> bool {
    find_label(test, text).is_some()
}

/// Returns whether any label's text contains `needle`.
pub(crate) fn label_containing(test: &TestingRunner, needle: &str) -> bool {
    test.find(|node, element| {
        Label::try_downcast(element)
            .filter(|l| l.text.contains(needle))
            .map(|_| node)
    })
    .is_some()
}
