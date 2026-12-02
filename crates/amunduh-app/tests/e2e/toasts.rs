use std::time::Duration;

use freya::prelude::*;
use freya_testing::prelude::*;

use super::support::{label_center, label_exists, launch_app_with};
use amunduh_app::{ToastStack, use_init_toasts};

fn harness() -> impl IntoElement {
    let toasts = use_init_toasts();
    rect()
        .expanded()
        .child(
            Button::new()
                .on_press(move |_| toasts.push_info("Download added"))
                .child("Show info"),
        )
        .child(
            Button::new()
                .on_press(move |_| toasts.push_error("Something failed"))
                .child("Show error"),
        )
        .child(ToastStack { toasts })
}

/// Returns the top-left corner of the first label with the given text.
fn label_min(test: &TestingRunner, text: &str) -> (f64, f64) {
    let node = test
        .find(|node, element| {
            Label::try_downcast(element)
                .filter(|l| l.text == text)
                .map(|_| node)
        })
        .unwrap_or_else(|| panic!("label `{text}` not found"));
    let area = node.layout().area;
    (area.min_x() as f64, area.min_y() as f64)
}

#[test]
fn info_toast_closes_after_about_five_seconds() {
    let mut test = launch_app_with(harness);

    // Click "Show info".
    let (x, y) = label_center(&test, "Show info");
    test.click_cursor((x, y));
    test.sync_and_update();

    // The toast appears in the top-right corner of the window.
    assert!(label_exists(&test, "Download added"));
    let (min_x, min_y) = label_min(&test, "Download added");
    assert!(min_x > 500.);
    assert!(min_y < 100.);

    // After about five seconds the info toast closes by itself.
    test.poll(Duration::from_millis(100), Duration::from_secs(6));

    assert!(!label_exists(&test, "Download added"));
}

#[test]
fn error_toast_stays_until_dismissed() {
    let mut test = launch_app_with(harness);

    // Click "Show error".
    let (x, y) = label_center(&test, "Show error");
    test.click_cursor((x, y));
    test.sync_and_update();

    assert!(label_exists(&test, "Something failed"));

    // Error toasts do not close by themselves.
    test.poll(Duration::from_millis(100), Duration::from_secs(6));

    assert!(label_exists(&test, "Something failed"));

    // Dismiss it with the × button.
    let (x, y) = label_center(&test, "×");
    test.click_cursor((x, y));
    test.sync_and_update();

    assert!(!label_exists(&test, "Something failed"));
}
