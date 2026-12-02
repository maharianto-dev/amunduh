//! Unit tests for [`run_download`], driven by shell scripts that replay recorded yt-dlp output.

use std::path::{Path, PathBuf};
use std::time::Duration;

use tokio::sync::mpsc;

use super::*;
use crate::download::{Download, DownloadId, DownloadState};
use crate::download_run::stage::Stage;
use crate::format::FormatChoice;
use crate::test_support::{exec_lock, script};

fn fixture(name: &str) -> String {
    format!(
        "{}/tests/fixtures/download/{name}",
        env!("CARGO_MANIFEST_DIR")
    )
}

/// Replays `stdout_fixture` (and optional stderr fixture) then exits with `code`.
fn replay_script(
    dir: &Path,
    stdout_fixture: &str,
    stderr_fixture: Option<&str>,
    code: i32,
) -> PathBuf {
    let mut body = format!("cat '{}'\n", fixture(stdout_fixture));
    if let Some(err) = stderr_fixture {
        body.push_str(&format!("cat '{}' >&2\n", fixture(err)));
    }
    body.push_str(&format!("exit {code}"));
    script(dir, "yt-dlp", &body)
}

/// A Download that writes into `dir`.
fn download(dir: &Path) -> Download {
    Download {
        id: DownloadId(7),
        video_id: "jNQXAC9IVRw".into(),
        title: "Me at the zoo".into(),
        channel: "jawed".into(),
        duration_secs: None,
        thumbnail_url: None,
        format_choice: FormatChoice::best_video_and_audio(),
        download_dir: dir.to_path_buf(),
        filename_template: "%(title)s [%(id)s].%(ext)s".into(),
        state: DownloadState::Queued,
        error_message: None,
        output_path: None,
        speed_summary: None,
        created_at_ms: 0,
        updated_at_ms: 0,
        finished_at_ms: None,
    }
}

/// Runs to the end, returning the outcome and every event received.
fn run(ytdlp: &Path, dl: &Download) -> (RunOutcome, Vec<RunEvent>) {
    let (tx, mut rx) = mpsc::unbounded_channel();
    let tools = RunTools {
        ytdlp: ytdlp.to_path_buf(),
        ffmpeg: None,
    };
    let outcome = crate::runtime::block_on(run_download(&tools, dl, &tx, &CancelToken::new()));
    drop(tx);
    let mut events = Vec::new();
    while let Ok(event) = rx.try_recv() {
        events.push(event);
    }
    (outcome, events)
}

#[test]
fn merge_run_is_done_with_stages_and_progress() {
    let _guard = exec_lock();
    let dir = tempfile::tempdir().unwrap();
    let ytdlp = replay_script(dir.path(), "merge.stdout.txt", None, 0);
    let dl = download(dir.path());

    let (outcome, events) = run(&ytdlp, &dl);

    assert_eq!(
        outcome,
        RunOutcome::Done {
            output_path: PathBuf::from("/downloads/Me at the zoo [jNQXAC9IVRw].webm")
        }
    );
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
    assert_eq!(progress, 18);
}

#[test]
fn already_downloaded_is_done() {
    let _guard = exec_lock();
    let dir = tempfile::tempdir().unwrap();
    let ytdlp = replay_script(dir.path(), "already.stdout.txt", None, 0);
    let dl = download(dir.path());

    let (outcome, events) = run(&ytdlp, &dl);

    match outcome {
        RunOutcome::Done { output_path } => {
            assert!(output_path.to_string_lossy().ends_with(".webm"))
        }
        other => panic!("expected Done, got {other:?}"),
    }
    assert!(events.is_empty());
}

#[test]
fn error_run_fails_with_ytdlp_message() {
    let _guard = exec_lock();
    let dir = tempfile::tempdir().unwrap();
    let ytdlp = replay_script(dir.path(), "error.stdout.txt", Some("error.stderr.txt"), 1);
    let dl = download(dir.path());

    let (outcome, _) = run(&ytdlp, &dl);

    assert_eq!(
        outcome,
        RunOutcome::Failed {
            message: "ERROR: [youtube] jNQXAC9IVRw: Requested format is not available. \
                      Use --list-formats for a list of available formats"
                .to_string(),
        }
    );
}

#[test]
fn missing_directory_fails_without_running() {
    let _guard = exec_lock();
    let dir = tempfile::tempdir().unwrap();
    let marker = dir.path().join("marker");
    let ytdlp = script(
        dir.path(),
        "yt-dlp",
        &format!("touch '{}'", marker.display()),
    );
    let dl = download(&dir.path().join("missing"));

    let (outcome, events) = run(&ytdlp, &dl);

    assert_eq!(
        outcome,
        RunOutcome::Failed {
            message: DIR_NOT_FOUND.to_string(),
        }
    );
    assert!(events.is_empty());
    assert!(!marker.exists());
}

#[test]
fn success_without_filepath_fails() {
    let _guard = exec_lock();
    let dir = tempfile::tempdir().unwrap();
    let ytdlp = script(dir.path(), "yt-dlp", "echo hello");
    let dl = download(dir.path());

    let (outcome, _) = run(&ytdlp, &dl);

    assert_eq!(
        outcome,
        RunOutcome::Failed {
            message: "yt-dlp finished without reporting the output file".to_string(),
        }
    );
}

#[test]
fn cancel_mid_run_is_cancelled() {
    let _guard = exec_lock();
    let dir = tempfile::tempdir().unwrap();
    let ytdlp = script(
        dir.path(),
        "yt-dlp",
        "echo '[download] Destination: /downloads/a.mp4'\nexec sleep 30",
    );
    let dl = download(dir.path());
    let tools = RunTools {
        ytdlp: ytdlp.to_path_buf(),
        ffmpeg: None,
    };
    let (tx, mut rx) = mpsc::unbounded_channel();
    let token = CancelToken::new();

    let (outcome, ()) = crate::runtime::block_on(async {
        tokio::time::timeout(Duration::from_secs(10), async {
            tokio::join!(run_download(&tools, &dl, &tx, &token), async {
                rx.recv().await;
                token.cancel(CancelReason::User);
            })
        })
        .await
        .unwrap()
    });

    assert_eq!(outcome, RunOutcome::Cancelled(CancelReason::User));
}

#[test]
fn unreadable_progress_line_fails() {
    let _guard = exec_lock();
    let dir = tempfile::tempdir().unwrap();
    let ytdlp = script(
        dir.path(),
        "yt-dlp",
        "echo 'amunduh-progress downloading x 1 NA NA NA'\necho 'amunduh-filepath /downloads/a.mp4'",
    );
    let dl = download(dir.path());

    let (outcome, _) = run(&ytdlp, &dl);

    match outcome {
        RunOutcome::Failed { message } => {
            assert!(
                message.starts_with("yt-dlp printed progress Amunduh couldn't read:"),
                "unexpected message: {message}"
            )
        }
        other => panic!("expected Failed, got {other:?}"),
    }
}

#[test]
fn missing_program_fails() {
    let _guard = exec_lock();
    let dir = tempfile::tempdir().unwrap();
    let dl = download(dir.path());
    let ytdlp = dir.path().join("nope");

    let (outcome, _) = run(&ytdlp, &dl);

    match outcome {
        RunOutcome::Failed { message } => {
            assert!(
                message.contains("couldn't run"),
                "unexpected message: {message}"
            )
        }
        other => panic!("expected Failed, got {other:?}"),
    }
}
