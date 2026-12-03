//! E2E tests for the Done tab (spec §7), against the fake yt-dlp and a fake opener.

use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::rc::Rc;

use amunduh_app::{AppContext, OpenPath, app_with};
use amunduh_core::download::DownloadState;
use amunduh_core::settings::Settings;
use amunduh_core::store::Store;
use amunduh_core::window::DEFAULT_WINDOW_SIZE;
use freya_testing::TestingRunner;

use super::download_run::{click, success_stdout, wait_for_state};
use super::fake_tools::FakeTools;
use super::support::{label_containing, label_exists, launch_tall_app_with, settings_env};
use super::video_entry::{enter_video, wait_for_label};

const METADATA_FIXTURE: &str = include_str!("fixtures/ytdlp-J-jNQXAC9IVRw.json");
const TITLE: &str = "Me at the zoo";
/// The merged file `success_stdout` reports, inside the Download Directory.
const FILE_NAME: &str = "Me at the zoo [jNQXAC9IVRw].webm";

/// What the fake opener was asked to open; set `fail` to make it return an error.
#[derive(Default)]
pub(super) struct OpenProbe {
    pub(super) opened: RefCell<Vec<PathBuf>>,
    pub(super) fail: Cell<bool>,
}

/// An app whose one Download is Done, showing the Done tab.
pub(super) struct DoneHarness {
    pub(super) test: TestingRunner,
    pub(super) store: Rc<Store>,
    pub(super) tools: FakeTools,
    pub(super) probe: Rc<OpenProbe>,
    /// Where the finished file is reported to be (the fake yt-dlp does not create it).
    pub(super) file: PathBuf,
}

/// An opener that records each path and fails while `probe.fail` is set.
fn fake_opener(probe: &Rc<OpenProbe>) -> OpenPath {
    let probe = Rc::clone(probe);
    Rc::new(move |path: &Path| {
        probe.opened.borrow_mut().push(path.to_path_buf());
        if probe.fail.get() {
            Err("no app can open this file".to_string())
        } else {
            Ok(())
        }
    })
}

/// Launches the app on `store` with the fake tools and opener; Downloads go to `dir`.
pub(super) fn launch_on(
    tools: &FakeTools,
    store: Rc<Store>,
    dir: &Path,
    probe: &Rc<OpenProbe>,
) -> TestingRunner {
    let (settings, _settings_probe) =
        settings_env(Settings::initial(dir.to_path_buf()), None, None);
    let ctx = AppContext::new(
        Vec::new(),
        DEFAULT_WINDOW_SIZE,
        tools.env_with_store(store, None),
        settings,
    )
    .with_opener(fake_opener(probe));
    launch_tall_app_with(move || app_with(ctx.clone()))
}

/// Runs one successful Download now into `dir`, then switches to the Done tab.
pub(super) fn finished_download(dir: &Path) -> DoneHarness {
    let tools = FakeTools::new()
        .with_tool("yt-dlp", "2026.11.01")
        .with_tool("ffmpeg", "7.1")
        .with_metadata("yt-dlp", METADATA_FIXTURE, "", "0")
        .with_download("yt-dlp", &success_stdout(dir), "", "0", None);
    let store = tools.store();
    let probe = Rc::new(OpenProbe::default());
    let mut test = launch_on(&tools, Rc::clone(&store), dir, &probe);
    enter_video(&mut test, "jNQXAC9IVRw");
    assert!(wait_for_label(&mut test, TITLE));
    click(&mut test, "Download now");
    assert!(wait_for_state(&mut test, &store, DownloadState::Done));
    click(&mut test, "Done");
    DoneHarness {
        test,
        store,
        tools,
        probe,
        file: dir.join(FILE_NAME),
    }
}

fn states(store: &Store) -> Vec<DownloadState> {
    store
        .list_downloads()
        .unwrap()
        .iter()
        .map(|d| d.state)
        .collect()
}

#[test]
fn done_row_shows_after_a_download_completes() {
    let dir = tempfile::tempdir().unwrap();
    let mut h = finished_download(dir.path());
    assert!(wait_for_label(&mut h.test, "Play"));
    assert!(label_exists(&h.test, "Open folder"));
    assert!(label_exists(&h.test, "Remove"));
    assert!(label_containing(&h.test, "Finished "));
    assert_eq!(states(&h.store), [DownloadState::Done]);
}

#[test]
fn play_opens_the_file_and_a_missing_file_shows_an_error() {
    let dir = tempfile::tempdir().unwrap();
    let mut h = finished_download(dir.path());
    std::fs::write(&h.file, b"video").unwrap();
    click(&mut h.test, "Play");
    assert_eq!(*h.probe.opened.borrow(), [h.file.clone()]);

    std::fs::remove_file(&h.file).unwrap();
    click(&mut h.test, "Play");
    assert!(wait_for_label(&mut h.test, "File missing"));
    assert!(label_containing(&h.test, "The file is missing"));
    // The opener isn't asked to open a file that is gone, and the app keeps running.
    assert_eq!(h.probe.opened.borrow().len(), 1);
    assert!(label_exists(&h.test, "Play"));
}

#[test]
fn open_folder_opens_the_containing_folder_and_opener_errors_show_a_toast() {
    let dir = tempfile::tempdir().unwrap();
    let mut h = finished_download(dir.path());
    std::fs::write(&h.file, b"video").unwrap();
    click(&mut h.test, "Open folder");
    assert_eq!(*h.probe.opened.borrow(), [dir.path().to_path_buf()]);

    h.probe.fail.set(true);
    click(&mut h.test, "Play");
    let error = format!(
        "Couldn't open {} (no app can open this file).",
        h.file.display()
    );
    assert!(wait_for_label(&mut h.test, &error));
    assert_eq!(h.probe.opened.borrow().len(), 2);
}

#[test]
fn remove_takes_the_row_out_and_leaves_the_file() {
    let dir = tempfile::tempdir().unwrap();
    let mut h = finished_download(dir.path());
    std::fs::write(&h.file, b"video").unwrap();
    click(&mut h.test, "Remove");
    assert!(wait_for_label(
        &mut h.test,
        "Finished downloads will appear here."
    ));
    assert!(states(&h.store).is_empty());
    assert!(h.file.exists());
}

#[test]
fn done_list_is_restored_after_restart() {
    let dir = tempfile::tempdir().unwrap();
    let h = finished_download(dir.path());
    drop(h.test);

    // A new app on a new connection to the same database file.
    let mut test = launch_on(&h.tools, h.tools.store(), dir.path(), &h.probe);
    click(&mut test, "Done");
    assert!(wait_for_label(&mut test, "Play"));
    assert!(label_containing(&test, "Finished "));
}
