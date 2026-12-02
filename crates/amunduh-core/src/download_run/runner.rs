//! Running one Download: spawn yt-dlp, stream typed events, finish with an outcome.

use std::path::PathBuf;
use std::process::ExitStatus;

use tokio::sync::mpsc;

use crate::download::{Download, DownloadId};
use crate::download_run::args::download_args;
use crate::download_run::cancel::{CancelReason, CancelToken};
use crate::download_run::parse::{OutputLine, Progress, parse_line};
use crate::download_run::stage::{Stage, StageTracker};
use crate::process::{StreamLine, StreamingChild, failure_message, spawn_streaming};

/// Failure message when the Download Directory does not exist; it is never created.
pub const DIR_NOT_FOUND: &str = "Download directory not found";

/// Something that happened while a Download runs.
#[derive(Debug, Clone, PartialEq)]
pub enum RunEvent {
    /// A new Stage started.
    Stage(Stage),
    /// A progress update for the current Stage.
    Progress(Progress),
}

/// How a run ended.
#[derive(Debug, Clone, PartialEq)]
pub enum RunOutcome {
    /// Finished (or was already downloaded) at this path.
    Done {
        /// The final output file.
        output_path: PathBuf,
    },
    /// Failed with a message for the user.
    Failed {
        /// What went wrong.
        message: String,
    },
    /// Stopped by [`CancelToken::cancel`], for this reason.
    Cancelled(CancelReason),
}

/// The Tool Paths a run needs.
#[derive(Debug, Clone, PartialEq)]
pub struct RunTools {
    /// The yt-dlp binary.
    pub ytdlp: PathBuf,
    /// ffmpeg, passed as `--ffmpeg-location` when known.
    pub ffmpeg: Option<PathBuf>,
}

/// Runs `download` to completion, sending events to `events`. Must run inside the tokio runtime.
pub async fn run_download(
    tools: &RunTools,
    download: &Download,
    events: &mpsc::UnboundedSender<RunEvent>,
    cancel: &CancelToken,
) -> RunOutcome {
    let id = download.id;
    let outcome = run_inner(tools, download, events, cancel).await;
    tracing::info!(download = id.0, ?outcome, "yt-dlp run ended");
    outcome
}

async fn run_inner(
    tools: &RunTools,
    download: &Download,
    events: &mpsc::UnboundedSender<RunEvent>,
    cancel: &CancelToken,
) -> RunOutcome {
    let id = download.id;
    if !download.download_dir.is_dir() {
        return RunOutcome::Failed {
            message: DIR_NOT_FOUND.to_string(),
        };
    }
    let args = download_args(download, tools.ffmpeg.as_deref());
    tracing::info!(download = id.0, program = %tools.ytdlp.display(), ?args, "starting yt-dlp");
    let mut child = match spawn_streaming(&tools.ytdlp, &args) {
        Ok(child) => child,
        Err(err) => {
            return RunOutcome::Failed {
                message: err.to_string(),
            };
        }
    };
    let mut collected = Collected::new(download);
    loop {
        tokio::select! {
            biased;
            reason = cancel.cancelled() => return stop(&mut child, id, reason).await,
            line = child.next_line() => match line {
                Some(line) => collected.on_line(line, events, id),
                None => break,
            },
        }
    }
    match child.wait().await {
        Ok(status) => collected.finish(status),
        Err(err) => RunOutcome::Failed {
            message: format!("couldn't wait for yt-dlp: {err}"),
        },
    }
}

/// Kills yt-dlp for a Cancel and waits for it to exit.
async fn stop(child: &mut StreamingChild, id: DownloadId, reason: CancelReason) -> RunOutcome {
    tracing::info!(download = id.0, ?reason, "cancelling yt-dlp");
    if let Err(err) = child.kill() {
        return RunOutcome::Failed {
            message: format!("couldn't stop yt-dlp: {err}"),
        };
    }
    match child.wait().await {
        Ok(_) => RunOutcome::Cancelled(reason),
        Err(err) => RunOutcome::Failed {
            message: format!("couldn't stop yt-dlp: {err}"),
        },
    }
}

/// What the run has seen so far.
struct Collected {
    tracker: StageTracker,
    output_path: Option<PathBuf>,
    stderr: Vec<String>,
    read_error: Option<String>,
    bad_line: Option<String>,
}

impl Collected {
    fn new(download: &Download) -> Self {
        Self {
            tracker: StageTracker::new(&download.format_choice),
            output_path: None,
            stderr: Vec::new(),
            read_error: None,
            bad_line: None,
        }
    }

    fn on_line(
        &mut self,
        line: StreamLine,
        events: &mpsc::UnboundedSender<RunEvent>,
        id: DownloadId,
    ) {
        match line {
            StreamLine::Stdout(text) => match parse_line(&text) {
                Ok(parsed) => self.on_output(parsed, events, id),
                Err(err) => {
                    tracing::error!(download = id.0, %err, "unreadable progress line");
                    if self.bad_line.is_none() {
                        self.bad_line = Some(text.clone());
                    }
                }
            },
            StreamLine::Stderr(text) => {
                tracing::warn!(download = id.0, "yt-dlp stderr: {text}");
                self.stderr.push(text);
            }
            StreamLine::ReadFailed(err) => {
                tracing::error!(download = id.0, %err, "couldn't read yt-dlp output");
                self.read_error = Some(format!("couldn't read yt-dlp output: {err}"));
            }
        }
    }

    fn on_output(
        &mut self,
        parsed: OutputLine,
        events: &mpsc::UnboundedSender<RunEvent>,
        id: DownloadId,
    ) {
        if let Some(stage) = self.tracker.on_line(&parsed) {
            tracing::info!(download = id.0, stage = stage.label(), "stage started");
            send(events, RunEvent::Stage(stage));
        }
        match parsed {
            OutputLine::Progress(progress) => send(events, RunEvent::Progress(progress)),
            OutputLine::FilePath(path) => self.output_path = Some(path),
            OutputLine::AlreadyDownloaded => tracing::info!(download = id.0, "already downloaded"),
            OutputLine::Destination(_) | OutputLine::Merging | OutputLine::Other => (),
        }
    }

    fn finish(self, status: ExitStatus) -> RunOutcome {
        if let Some(message) = self.read_error {
            return RunOutcome::Failed { message };
        }
        if !status.success() {
            return RunOutcome::Failed {
                message: failure_message("yt-dlp", &self.stderr.join("\n"), status),
            };
        }
        if let Some(line) = self.bad_line {
            return RunOutcome::Failed {
                message: format!("yt-dlp printed progress Amunduh couldn't read: {line}"),
            };
        }
        match self.output_path {
            Some(output_path) => RunOutcome::Done { output_path },
            None => RunOutcome::Failed {
                message: "yt-dlp finished without reporting the output file".to_string(),
            },
        }
    }
}

/// Sends an event; a closed receiver only means nobody is watching progress any more.
fn send(events: &mpsc::UnboundedSender<RunEvent>, event: RunEvent) {
    if let Err(err) = events.send(event) {
        tracing::debug!(%err, "run event not delivered");
    }
}

#[cfg(all(test, unix))]
mod tests;
