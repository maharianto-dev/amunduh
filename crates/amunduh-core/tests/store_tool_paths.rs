use std::path::{Path, PathBuf};

use amunduh_core::store::Store;
use amunduh_core::tools::Tool;

fn open(path: &Path) -> Store {
    Store::open(path).unwrap()
}

#[test]
fn fresh_db_has_no_tool_paths() {
    let dir = tempfile::tempdir().unwrap();
    let store = open(&dir.path().join("store.sqlite"));
    for tool in Tool::ALL {
        assert_eq!(store.load_tool_path(tool).unwrap(), None);
    }
}

#[test]
fn tool_path_round_trips_across_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("store.sqlite");
    open(&path)
        .save_tool_path(Tool::YtDlp, Path::new("/opt/bin/yt-dlp"))
        .unwrap();
    assert_eq!(
        open(&path).load_tool_path(Tool::YtDlp).unwrap(),
        Some(PathBuf::from("/opt/bin/yt-dlp"))
    );
    assert_eq!(open(&path).load_tool_path(Tool::Ffmpeg).unwrap(), None);
}

#[test]
fn clearing_forgets_the_tool_path() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("store.sqlite");
    open(&path)
        .save_tool_path(Tool::YtDlp, Path::new("/opt/bin/yt-dlp"))
        .unwrap();
    {
        let store = open(&path);
        store.clear_tool_path(Tool::YtDlp).unwrap();
        // Clearing a path that was never set is fine.
        store.clear_tool_path(Tool::Ffmpeg).unwrap();
    }
    assert_eq!(open(&path).load_tool_path(Tool::YtDlp).unwrap(), None);
}

#[test]
fn saving_again_replaces_the_tool_path() {
    let dir = tempfile::tempdir().unwrap();
    let store = open(&dir.path().join("store.sqlite"));
    store
        .save_tool_path(Tool::Ffmpeg, Path::new("/a/ffmpeg"))
        .unwrap();
    store
        .save_tool_path(Tool::Ffmpeg, Path::new("/b/ffmpeg"))
        .unwrap();
    assert_eq!(
        store.load_tool_path(Tool::Ffmpeg).unwrap(),
        Some(PathBuf::from("/b/ffmpeg"))
    );
}
