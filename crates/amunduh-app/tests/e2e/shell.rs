use super::support::{label_center, label_exists, launch_app};

#[test]
fn navigating_to_settings_and_back_keeps_footer() {
    let mut test = launch_app();

    // Initial state: downloads page with the footer.
    assert!(label_exists(&test, "Your downloads will appear here."));
    assert!(label_exists(&test, "Created by maharianto · 2026"));

    // Navigate to Settings via the sidebar.
    let (x, y) = label_center(&test, "Settings");
    test.click_cursor((x, y));
    test.sync_and_update();

    assert!(label_exists(&test, "Settings will appear here."));
    assert!(!label_exists(&test, "Your downloads will appear here."));
    assert!(label_exists(&test, "Created by maharianto · 2026"));

    // Navigate back to Downloads via the sidebar.
    let (x, y) = label_center(&test, "Downloads");
    test.click_cursor((x, y));
    test.sync_and_update();

    assert!(label_exists(&test, "Your downloads will appear here."));
    assert!(!label_exists(&test, "Settings will appear here."));
    assert!(label_exists(&test, "Created by maharianto · 2026"));
}
