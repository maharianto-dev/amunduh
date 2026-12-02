//! How a run changes a Download's Download State.

use crate::download::{Download, DownloadState};
use crate::download_run::cancel::CancelReason;
use crate::download_run::runner::RunOutcome;

/// Marks `download` as Downloading; clears an earlier error.
pub fn mark_started(download: &mut Download, now_ms: i64) {
    download.state = DownloadState::Downloading;
    download.error_message = None;
    download.updated_at_ms = now_ms;
}

/// Applies how the run ended. A Cancel for quitting the app puts the Download
/// back in the Queue (spec §6).
pub fn mark_finished(download: &mut Download, outcome: RunOutcome, now_ms: i64) {
    download.updated_at_ms = now_ms;
    match outcome {
        RunOutcome::Done { output_path } => {
            download.state = DownloadState::Done;
            download.output_path = Some(output_path);
            download.error_message = None;
            download.finished_at_ms = Some(now_ms);
        }
        RunOutcome::Failed { message } => {
            download.state = DownloadState::Failed;
            download.error_message = Some(message);
        }
        RunOutcome::Cancelled(CancelReason::Quit) => download.state = DownloadState::Queued,
        RunOutcome::Cancelled(CancelReason::User) => download.state = DownloadState::Cancelled,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::download::DownloadId;
    use crate::format::FormatChoice;
    use std::path::PathBuf;

    fn sample() -> Download {
        Download {
            id: DownloadId(1),
            video_id: "vid-1".into(),
            title: "Title".into(),
            channel: "Channel".into(),
            duration_secs: None,
            thumbnail_url: None,
            format_choice: FormatChoice::best_video_and_audio(),
            download_dir: PathBuf::from("/downloads"),
            filename_template: "%(title)s.%(ext)s".into(),
            state: DownloadState::Queued,
            error_message: Some("old".into()),
            output_path: None,
            speed_summary: None,
            created_at_ms: 0,
            updated_at_ms: 0,
            finished_at_ms: None,
        }
    }

    #[test]
    fn started_is_downloading_and_clears_error() {
        let mut d = sample();
        mark_started(&mut d, 5);
        assert_eq!(d.state, DownloadState::Downloading);
        assert_eq!(d.updated_at_ms, 5);
        assert_eq!(d.error_message, None);
    }

    #[test]
    fn done_saves_path_and_finish_time() {
        let mut d = sample();
        mark_finished(
            &mut d,
            RunOutcome::Done {
                output_path: PathBuf::from("/downloads/Title.mp4"),
            },
            7,
        );
        assert_eq!(d.state, DownloadState::Done);
        assert_eq!(d.output_path, Some(PathBuf::from("/downloads/Title.mp4")));
        assert_eq!(d.finished_at_ms, Some(7));
        assert_eq!(d.updated_at_ms, 7);
        assert_eq!(d.error_message, None);
    }

    #[test]
    fn failed_keeps_message() {
        let mut d = sample();
        mark_finished(
            &mut d,
            RunOutcome::Failed {
                message: "boom".into(),
            },
            9,
        );
        assert_eq!(d.state, DownloadState::Failed);
        assert_eq!(d.error_message, Some("boom".into()));
        assert_eq!(d.updated_at_ms, 9);
    }

    #[test]
    fn cancel_is_cancelled() {
        let mut d = sample();
        mark_finished(&mut d, RunOutcome::Cancelled(CancelReason::User), 11);
        assert_eq!(d.state, DownloadState::Cancelled);
        assert_eq!(d.updated_at_ms, 11);
    }

    #[test]
    fn cancel_while_quitting_is_queued() {
        let mut d = sample();
        mark_finished(&mut d, RunOutcome::Cancelled(CancelReason::Quit), 13);
        assert_eq!(d.state, DownloadState::Queued);
        assert_eq!(d.updated_at_ms, 13);
    }
}
