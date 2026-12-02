use std::cell::{Cell, RefCell};
use std::ffi::OsString;
use std::path::PathBuf;
use std::rc::Rc;

use amunduh_app::{SettingsEnv, ToolEnv};
use amunduh_core::settings::{LogLevel, Settings};
use amunduh_core::store::Store;
use freya::prelude::*;
use freya_testing::TestingNode;
use freya_testing::prelude::*;

/// A ToolEnv with no Store and an empty search path, so Auto-Detect finds nothing.
pub(crate) fn no_tools() -> ToolEnv {
    ToolEnv::new(None, OsString::new(), Rc::new(|_| None))
}

/// Settings with no Store, a picker that cancels, a no-op log level and a light OS.
pub(crate) fn no_settings() -> SettingsEnv {
    SettingsEnv::new(
        Settings::initial(PathBuf::from("/tmp/amunduh-e2e-downloads")),
        None,
        Rc::new(|| None),
        Rc::new(|_| Ok(())),
        Rc::new(|| false),
    )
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

/// Launches the given app function in a 1000x1600 test window, tall enough that the
/// whole Settings page fits without scrolling, and syncs once.
pub(crate) fn launch_tall_app_with<F, E>(app: F) -> TestingRunner
where
    F: Fn() -> E + 'static,
    E: IntoElement,
{
    let mut test = TestingRunner::new(app, Size2D::new(1000., 1600.), |_| {}, 1.0).0;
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

/// Backgrounds of Freya's light_theme() and dark_theme().
const LIGHT_BACKGROUND: Color = Color::from_rgb(250, 250, 250);
const DARK_BACKGROUND: Color = Color::from_rgb(20, 20, 20);

/// Whether the app is painted with the dark theme, judged by the first rect with a theme background.
pub(crate) fn app_is_dark(test: &TestingRunner) -> bool {
    let background = test
        .find(|_, element| {
            Rect::try_downcast(element).and_then(|rect| match rect.style.background {
                Fill::Color(color) if color == LIGHT_BACKGROUND || color == DARK_BACKGROUND => {
                    Some(color)
                }
                _ => None,
            })
        })
        .expect("no rect painted with a theme background");
    background == DARK_BACKGROUND
}

/// Clicks the label with `text`, scrolling the page down first while it is below the 700px window.
pub(crate) fn click_label(test: &mut TestingRunner, text: &str) {
    for _ in 0..10 {
        let (_, y) = label_center(test, text);
        if y < 680.0 {
            break;
        }
        test.scroll((600.0, 400.0), (0.0, -100.0));
    }
    let point = label_center(test, text);
    assert!(point.1 < 700.0, "label `{text}` is still below the window");
    test.click_cursor(point);
    test.sync_and_update();
}

/// What a SettingsEnv built by `settings_env` recorded.
#[derive(Default)]
pub(crate) struct SettingsProbe {
    /// Log levels the app switched to, in order.
    pub(crate) log_levels: RefCell<Vec<LogLevel>>,
    /// The OS dark preference the app sees; tests flip it.
    pub(crate) os_dark: Cell<bool>,
}

/// A SettingsEnv starting from `settings`, saving into `store`, whose picker returns `picked`,
/// and which records log level switches and reads the OS theme from the returned probe.
pub(crate) fn settings_env(
    settings: Settings,
    store: Option<Rc<Store>>,
    picked: Option<PathBuf>,
) -> (SettingsEnv, Rc<SettingsProbe>) {
    let probe = Rc::new(SettingsProbe::default());
    let levels = Rc::clone(&probe);
    let os = Rc::clone(&probe);
    let env = SettingsEnv::new(
        settings,
        store,
        Rc::new(move || picked.clone()),
        Rc::new(move |level| {
            levels.log_levels.borrow_mut().push(level);
            Ok(())
        }),
        Rc::new(move || os.os_dark.get()),
    );
    (env, probe)
}
