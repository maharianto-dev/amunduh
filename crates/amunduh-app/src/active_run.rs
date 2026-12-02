//! The running Download: what yt-dlp reported last, and its speed history
//! for the speed panel and the Speed Summary (spec §6).

use std::path::Path;

use amunduh_core::download::{Download, DownloadState, SpeedSummary};
use amunduh_core::download_run::parse::Progress;
use amunduh_core::download_run::runner::RunEvent;
use amunduh_core::download_run::speed::SpeedHistory;
use amunduh_core::download_run::stage::Stage;

/// The running Download and what yt-dlp reported last.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ActiveRun {
    pub(crate) download: Download,
    pub(crate) stage: Option<Stage>,
    pub(crate) progress: Option<Progress>,
    pub(crate) speed: SpeedHistory,
    /// When the run started, in Unix epoch milliseconds.
    pub(crate) started_at_ms: i64,
}

impl ActiveRun {
    /// A run of `download` that started at `started_at_ms`.
    pub(crate) fn new(download: Download, started_at_ms: i64) -> Self {
        Self {
            download,
            stage: None,
            progress: None,
            speed: SpeedHistory::new(),
            started_at_ms,
        }
    }

    /// Milliseconds since the run started; 0 if the clock went backwards.
    pub(crate) fn elapsed_ms(&self, now_ms: i64) -> u64 {
        u64::try_from(now_ms - self.started_at_ms).unwrap_or(0)
    }

    /// Takes in one event from yt-dlp that arrived at `now_ms`.
    pub(crate) fn apply(&mut self, event: RunEvent, now_ms: i64) {
        let at_ms = self.elapsed_ms(now_ms);
        match event {
            RunEvent::Stage(stage) => {
                self.stage = Some(stage);
                self.progress = None;
                self.speed.on_stage(at_ms, stage);
            }
            RunEvent::Progress(progress) => {
                self.speed.on_progress(at_ms, &progress);
                self.progress = Some(progress);
            }
        }
    }
}

/// Sets the Speed Summary of a Done `download` from its `run`. Other
/// outcomes are left alone. A run with no speed readings gets none either.
/// If the output file can't be read, the error is logged and no Speed
/// Summary is saved.
pub(crate) fn attach_speed_summary(download: &mut Download, run: &ActiveRun, now_ms: i64) {
    if download.state != DownloadState::Done {
        return;
    }
    let Some(path) = download.output_path.as_deref() else {
        tracing::error!(download = download.id.0, "Done download has no output path");
        return;
    };
    match speed_summary(run, now_ms, path) {
        Ok(Some(summary)) => download.speed_summary = Some(summary),
        Ok(None) => tracing::info!(
            download = download.id.0,
            "no speed was reported; no Speed Summary saved"
        ),
        Err(e) => tracing::error!(
            download = download.id.0,
            path = %path.display(),
            error = %e,
            "could not read the output file size; no Speed Summary saved"
        ),
    }
}

fn speed_summary(
    run: &ActiveRun,
    now_ms: i64,
    path: &Path,
) -> std::io::Result<Option<SpeedSummary>> {
    let final_size_bytes = std::fs::metadata(path)?.len();
    Ok(run.speed.summary(run.elapsed_ms(now_ms), final_size_bytes))
}

#[cfg(test)]
mod tests {
    use super::*;
    use amunduh_core::download::DownloadId;
    use amunduh_core::format::FormatChoice;
    use std::path::PathBuf;

    fn download(state: DownloadState, output_path: Option<PathBuf>) -> Download {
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
            state,
            error_message: None,
            output_path,
            speed_summary: None,
            created_at_ms: 0,
            updated_at_ms: 0,
            finished_at_ms: None,
        }
    }

    fn progress(speed_bps: f64) -> Progress {
        Progress {
            downloaded_bytes: 0,
            total_bytes: None,
            speed_bps: Some(speed_bps),
            eta_secs: None,
        }
    }

    #[test]
    fn events_update_stage_progress_and_history() {
        let mut run = ActiveRun::new(download(DownloadState::Downloading, None), 10_000);
        run.apply(RunEvent::Stage(Stage::DownloadingVideo), 10_000);
        run.apply(RunEvent::Progress(progress(100.0)), 10_500);
        run.apply(RunEvent::Progress(progress(300.0)), 11_600);
        assert_eq!(run.stage, Some(Stage::DownloadingVideo));
        assert_eq!(run.progress, Some(progress(300.0)));
        assert_eq!(run.speed.samples().len(), 2);
        assert_eq!(run.speed.bands(12_000).len(), 1);
    }

    #[test]
    fn done_gets_a_speed_summary_with_the_file_size() {
        let dir = tempfile::tempdir().expect("temp dir");
        let file = dir.path().join("video.mp4");
        std::fs::write(&file, vec![0u8; 1234]).expect("write file");
        let mut run = ActiveRun::new(download(DownloadState::Downloading, None), 1_000);
        run.apply(RunEvent::Progress(progress(200.0)), 1_000);
        let mut d = download(DownloadState::Done, Some(file));
        attach_speed_summary(&mut d, &run, 6_000);
        assert_eq!(
            d.speed_summary,
            Some(SpeedSummary {
                min_bps: 200,
                max_bps: 200,
                avg_bps: 200,
                total_time_ms: 5_000,
                final_size_bytes: 1234,
            })
        );
    }

    #[test]
    fn missing_output_file_saves_no_summary() {
        let run = ActiveRun::new(download(DownloadState::Downloading, None), 0);
        let mut d = download(
            DownloadState::Done,
            Some(PathBuf::from("/no/such/file.mp4")),
        );
        attach_speed_summary(&mut d, &run, 1);
        assert_eq!(d.speed_summary, None);
    }

    #[test]
    fn failed_downloads_get_no_summary() {
        let run = ActiveRun::new(download(DownloadState::Downloading, None), 0);
        let mut d = download(DownloadState::Failed, None);
        attach_speed_summary(&mut d, &run, 1);
        assert_eq!(d.speed_summary, None);
    }
}
