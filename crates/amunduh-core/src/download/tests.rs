//! Unit tests for Download States, the duplicate check and timestamps.
use super::*;

use crate::format::{FormatChoice, GenericFormat, Selection};
use std::path::PathBuf;

#[test]
fn all_covers_every_state() {
    assert_eq!(DownloadState::ALL.len(), 5);
    for state in DownloadState::ALL {
        let parsed: Result<DownloadState, _> = state.as_str().parse();
        assert_eq!(parsed.unwrap(), state);
    }
}

#[test]
fn labels_are_capitalised() {
    assert_eq!(DownloadState::Done.label(), "Done");
    assert_eq!(DownloadState::Cancelled.label(), "Cancelled");
}

#[test]
fn unknown_state_is_an_error() {
    let err = "paused".parse::<DownloadState>().unwrap_err();
    assert_eq!(err.kind, "download state");
    assert_eq!(err.value, "paused");
}

fn queued(video_id: &str, choice: FormatChoice, state: DownloadState) -> Download {
    Download {
        id: DownloadId(1),
        video_id: video_id.into(),
        title: "Title".into(),
        channel: "Channel".into(),
        duration_secs: None,
        thumbnail_url: None,
        format_choice: choice,
        download_dir: PathBuf::from("/downloads"),
        filename_template: "%(title)s.%(ext)s".into(),
        state,
        error_message: None,
        output_path: None,
        speed_summary: None,
        created_at_ms: 0,
        updated_at_ms: 0,
        finished_at_ms: None,
    }
}

fn new_download(video_id: &str, choice: FormatChoice) -> NewDownload {
    NewDownload {
        video_id: video_id.into(),
        title: "Title".into(),
        channel: "Channel".into(),
        duration_secs: None,
        thumbnail_url: None,
        format_choice: choice,
        download_dir: PathBuf::from("/downloads"),
        filename_template: "%(title)s.%(ext)s".into(),
    }
}

fn video_only() -> FormatChoice {
    FormatChoice::new(Some(Selection::Generic(GenericFormat::BestVideo)), None).unwrap()
}

#[test]
fn only_done_is_outside_the_queue() {
    assert!(DownloadState::Queued.in_queue());
    assert!(DownloadState::Downloading.in_queue());
    assert!(DownloadState::Failed.in_queue());
    assert!(DownloadState::Cancelled.in_queue());
    assert!(!DownloadState::Done.in_queue());
}

#[test]
fn same_video_and_choice_in_queue_is_a_duplicate() {
    let queue = [queued(
        "abc",
        FormatChoice::best_video_and_audio(),
        DownloadState::Failed,
    )];
    assert!(is_duplicate(
        &queue,
        &new_download("abc", FormatChoice::best_video_and_audio())
    ));
}

#[test]
fn another_choice_or_video_is_not_a_duplicate() {
    let queue = [queued(
        "abc",
        FormatChoice::best_video_and_audio(),
        DownloadState::Queued,
    )];
    assert!(!is_duplicate(&queue, &new_download("abc", video_only())));
    assert!(!is_duplicate(
        &queue,
        &new_download("xyz", FormatChoice::best_video_and_audio())
    ));
}

#[test]
fn done_downloads_are_not_duplicates() {
    let queue = [queued(
        "abc",
        FormatChoice::best_video_and_audio(),
        DownloadState::Done,
    )];
    assert!(!is_duplicate(
        &queue,
        &new_download("abc", FormatChoice::best_video_and_audio())
    ));
}
