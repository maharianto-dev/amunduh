//! Opt-in smoke test: downloads "Me at the zoo" (19 s) with the real yt-dlp and ffmpeg.
//! Run with `cargo test -p amunduh-core --test download_smoke -- --ignored`; needs network.

use amunduh_core::download::{Download, DownloadId, DownloadState};
use amunduh_core::download_run::cancel::CancelToken;
use amunduh_core::download_run::runner::{RunEvent, RunOutcome, RunTools, run_download};
use amunduh_core::download_run::stage::Stage;
use amunduh_core::format::FormatChoice;
use amunduh_core::runtime::block_on;

#[test]
#[ignore = "needs network and yt-dlp + ffmpeg on PATH"]
fn downloads_a_short_public_video() {
    let ytdlp = which::which("yt-dlp").expect("yt-dlp on PATH");
    let ffmpeg = which::which("ffmpeg").expect("ffmpeg on PATH");
    let dir = tempfile::tempdir().expect("tempdir");

    let download = Download {
        id: DownloadId(1),
        video_id: "jNQXAC9IVRw".into(),
        title: "Me at the zoo".into(),
        channel: "jawed".into(),
        duration_secs: Some(19),
        thumbnail_url: None,
        format_choice: FormatChoice::best_video_and_audio(),
        download_dir: dir.path().to_path_buf(),
        filename_template: "%(title)s [%(id)s].%(ext)s".into(),
        state: DownloadState::Queued,
        error_message: None,
        output_path: None,
        speed_summary: None,
        created_at_ms: 0,
        updated_at_ms: 0,
        finished_at_ms: None,
    };

    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
    let cancel = CancelToken::new();
    let tools = RunTools {
        ytdlp,
        ffmpeg: Some(ffmpeg),
    };
    let outcome = block_on(run_download(&tools, &download, &tx, &cancel));
    drop(tx);

    let mut events = Vec::new();
    while let Ok(event) = rx.try_recv() {
        events.push(event);
    }

    match outcome {
        RunOutcome::Done { output_path } => {
            assert!(
                output_path.starts_with(dir.path()),
                "output {output_path:?} is not inside the download dir"
            );
            assert!(
                output_path.is_file(),
                "output {output_path:?} is not a file"
            );
        }
        other => panic!("expected Done, got {other:?}"),
    }

    let stages: Vec<Stage> = events
        .iter()
        .filter_map(|event| match event {
            RunEvent::Stage(stage) => Some(*stage),
            RunEvent::Progress(_) => None,
        })
        .collect();
    assert_eq!(
        stages,
        vec![
            Stage::DownloadingVideo,
            Stage::DownloadingAudio,
            Stage::Merging
        ]
    );

    let progress = events
        .iter()
        .filter(|event| matches!(event, RunEvent::Progress(_)))
        .count();
    assert!(progress > 0, "expected at least one Progress event");
}
