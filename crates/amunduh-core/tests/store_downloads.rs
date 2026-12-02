use amunduh_core::download::{DownloadId, DownloadState, NewDownload, SpeedSummary};
use amunduh_core::format::{FormatChoice, GenericFormat, Selection};
use amunduh_core::store::{Store, StoreError};

fn video_only() -> FormatChoice {
    FormatChoice::new(Some(Selection::Generic(GenericFormat::BestVideo)), None).unwrap()
}

fn sample(format: FormatChoice) -> NewDownload {
    NewDownload {
        video_id: "dQw4w9WgXcQ".into(),
        title: "Some title".into(),
        channel: "Some channel".into(),
        duration_secs: Some(212),
        thumbnail_url: Some("https://i.ytimg.com/vi/dQw4w9WgXcQ/hq.jpg".into()),
        format_choice: format,
        download_dir: "/videos".into(),
        filename_template: "%(title)s.%(ext)s".into(),
    }
}

fn open_store(dir: &tempfile::TempDir) -> Store {
    let path = dir.path().join("store.db");
    Store::open(&path).unwrap()
}

#[test]
fn added_download_is_queued_and_readable() {
    let dir = tempfile::tempdir().unwrap();
    let store = open_store(&dir);

    let now_ms = 1_700_000_000_000;
    let new = sample(video_only());
    let added = store.add_download(&new, now_ms).unwrap();

    assert_eq!(added.state, DownloadState::Queued);
    assert_eq!(added.created_at_ms, now_ms);
    assert_eq!(added.updated_at_ms, now_ms);
    assert!(added.finished_at_ms.is_none());

    let read = store.download(added.id).unwrap().expect("download exists");
    assert_eq!(read, added);
}

#[test]
fn specific_format_round_trips_across_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let (id, expected) = {
        let store = open_store(&dir);
        let new = sample(
            FormatChoice::new(
                Some(Selection::Specific("137".into())),
                Some(Selection::Specific("140".into())),
            )
            .unwrap(),
        );
        let added = store.add_download(&new, 1_700_000_000_000).unwrap();
        (added.id, added)
    };

    let reopened = open_store(&dir);
    let read = reopened.download(id).unwrap().expect("download exists");
    assert_eq!(read, expected);
}

#[test]
fn unknown_id_is_none() {
    let dir = tempfile::tempdir().unwrap();
    let store = open_store(&dir);

    let read = store.download(DownloadId(999)).unwrap();
    assert!(read.is_none());
}

#[test]
fn every_download_state_round_trips_across_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let now_ms = 1_700_000_000_000;
    let expected = {
        let store = open_store(&dir);
        let mut expected = Vec::new();

        for state in DownloadState::ALL {
            let new = sample(video_only());
            let added = store.add_download(&new, now_ms).unwrap();

            let mut updated = added;
            updated.state = state;
            updated.updated_at_ms += 1000;
            match state {
                DownloadState::Failed => {
                    updated.error_message = Some("HTTP Error 403".into());
                }
                DownloadState::Done => {
                    updated.output_path = Some("/videos/Some title.mp4".into());
                    updated.finished_at_ms = Some(now_ms + 1_000);
                    updated.speed_summary = Some(SpeedSummary {
                        min_bps: 1_000,
                        max_bps: 9_000_000,
                        avg_bps: 4_500_000,
                        total_time_ms: 42_000,
                        final_size_bytes: 189_000_000,
                    });
                }
                _ => {}
            }

            store.update_download(&updated).unwrap();
            expected.push(updated);
        }

        expected
    };

    let reopened = open_store(&dir);
    assert_eq!(reopened.list_downloads().unwrap(), expected);
}

#[test]
fn deleted_download_is_gone() {
    let dir = tempfile::tempdir().unwrap();
    let store = open_store(&dir);

    let first = store
        .add_download(&sample(video_only()), 1_700_000_000_000)
        .unwrap();
    let second = store
        .add_download(
            &sample(
                FormatChoice::new(
                    Some(Selection::Specific("137".into())),
                    Some(Selection::Specific("140".into())),
                )
                .unwrap(),
            ),
            1_700_000_000_000,
        )
        .unwrap();

    store.delete_download(first.id).unwrap();

    assert!(store.download(first.id).unwrap().is_none());
    assert_eq!(store.list_downloads().unwrap(), vec![second]);
}

#[test]
fn updating_or_deleting_unknown_id_is_not_found() {
    let dir = tempfile::tempdir().unwrap();
    let store = open_store(&dir);

    let mut ghost = store
        .add_download(&sample(video_only()), 1_700_000_000_000)
        .unwrap();
    ghost.id = DownloadId(999);

    assert!(matches!(
        store.update_download(&ghost),
        Err(StoreError::DownloadNotFound(999))
    ));
    assert!(matches!(
        store.delete_download(DownloadId(999)),
        Err(StoreError::DownloadNotFound(999))
    ));
}

#[test]
fn interrupted_downloads_go_back_to_queued() {
    let dir = tempfile::tempdir().unwrap();
    let store = open_store(&dir);

    let mut first = store
        .add_download(&sample(video_only()), 1_700_000_000_000)
        .unwrap();
    let second = store
        .add_download(&sample(video_only()), 1_700_000_000_001)
        .unwrap();

    first.state = DownloadState::Downloading;
    store.update_download(&first).unwrap();

    let reset = store.reset_interrupted_downloads(42).unwrap();
    assert_eq!(reset, vec![first.id]);

    let restored = store.download(first.id).unwrap().unwrap();
    assert_eq!(restored.state, DownloadState::Queued);
    assert_eq!(restored.updated_at_ms, 42);

    let untouched = store.download(second.id).unwrap().unwrap();
    assert_eq!(untouched.state, DownloadState::Queued);
    assert_eq!(untouched.updated_at_ms, 1_700_000_000_001);
}
