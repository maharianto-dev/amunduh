use std::time::Duration;

use freya::prelude::*;

use super::support::{label_center, label_exists, label_top_left, launch_app_with};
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

#[test]
fn info_toast_closes_after_about_five_seconds() {
    let mut test = launch_app_with(harness);

    // Click "Show info".
    let (x, y) = label_center(&test, "Show info");
    test.click_cursor((x, y));
    test.sync_and_update();

    // The toast appears in the top-right corner of the window.
    assert!(label_exists(&test, "Download added"));
    let (top_left_x, top_left_y) = label_top_left(&test, "Download added");
    assert!(top_left_x > 500.);
    assert!(top_left_y < 100.);

    // Four seconds in, the toast is still on screen...
    test.poll(Duration::from_millis(100), Duration::from_secs(4));
    assert!(label_exists(&test, "Download added"));

    // ...but after about five seconds it closes by itself.
    test.poll(Duration::from_millis(100), Duration::from_secs(2));
    assert!(!label_exists(&test, "Download added"));
}

#[test]
fn toasts_stack_downwards_in_top_right_corner() {
    let mut test = launch_app_with(harness);

    // Click "Show info", then "Show error".
    let (x, y) = label_center(&test, "Show info");
    test.click_cursor((x, y));
    test.sync_and_update();

    let (x, y) = label_center(&test, "Show error");
    test.click_cursor((x, y));
    test.sync_and_update();

    // Both toasts are visible in the top-right corner...
    assert!(label_exists(&test, "Download added"));
    assert!(label_exists(&test, "Something failed"));
    let (info_x, info_y) = label_top_left(&test, "Download added");
    let (error_x, error_y) = label_top_left(&test, "Something failed");
    assert!(info_x > 500.);
    assert!(error_x > 500.);

    // ...and the newer toast stacks below the older one.
    assert!(error_y > info_y);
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
