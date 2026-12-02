use amunduh_app::startup::start_in;
use amunduh_core::paths::AppDirs;
use amunduh_core::window::WindowSize;

#[test]
fn window_size_is_restored_after_restart() {
    let home = tempfile::tempdir().unwrap();
    let dirs = AppDirs::under_home(home.path());

    // First launch: save a non-default window size.
    let first = start_in(&dirs);
    first
        .store
        .as_ref()
        .unwrap()
        .save_window_size(WindowSize {
            width: 1300.0,
            height: 850.0,
        })
        .unwrap();
    drop(first);

    // Second launch in the same process can't install logging again, so this
    // test only checks the window size (don't assert `problems` is empty).
    let second = start_in(&dirs);
    assert_eq!(
        second.window_size,
        WindowSize {
            width: 1300.0,
            height: 850.0
        }
    );
}
