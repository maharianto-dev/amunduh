use std::path::PathBuf;
use std::str::FromStr;

use crate::format::FormatChoice;
use crate::parse::UnknownVariant;

/// Where a Download is in its life: its Download State.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DownloadState {
    /// Waiting for a worker to pick it up.
    Queued,
    /// Actively downloading.
    Downloading,
    /// Finished successfully.
    Done,
    /// Failed with an error.
    Failed,
    /// Cancelled by the user.
    Cancelled,
}

impl DownloadState {
    /// Every [`DownloadState`], in display order.
    pub const ALL: [DownloadState; 5] = [
        Self::Queued,
        Self::Downloading,
        Self::Done,
        Self::Failed,
        Self::Cancelled,
    ];
    /// The stable string form used in storage.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Queued => "queued",
            Self::Downloading => "downloading",
            Self::Done => "done",
            Self::Failed => "failed",
            Self::Cancelled => "cancelled",
        }
    }

    /// The name shown to the user.
    pub fn label(self) -> &'static str {
        match self {
            Self::Queued => "Queued",
            Self::Downloading => "Downloading",
            Self::Done => "Done",
            Self::Failed => "Failed",
            Self::Cancelled => "Cancelled",
        }
    }
}

impl FromStr for DownloadState {
    type Err = UnknownVariant;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "queued" => Ok(Self::Queued),
            "downloading" => Ok(Self::Downloading),
            "done" => Ok(Self::Done),
            "failed" => Ok(Self::Failed),
            "cancelled" => Ok(Self::Cancelled),
            other => Err(UnknownVariant {
                kind: "download state",
                value: other.to_string(),
            }),
        }
    }
}

/// A database row identifier for a download.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DownloadId(pub i64);

/// Speed statistics gathered while a download ran.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpeedSummary {
    /// Slowest observed speed in bytes per second.
    pub min_bps: u64,
    /// Fastest observed speed in bytes per second.
    pub max_bps: u64,
    /// Average speed in bytes per second.
    pub avg_bps: u64,
    /// Total time the download took, in milliseconds.
    pub total_time_ms: u64,
    /// Final size of the output file in bytes.
    pub final_size_bytes: u64,
}

/// Everything needed to queue a new download.
#[derive(Debug, Clone, PartialEq)]
pub struct NewDownload {
    /// The video's platform id (e.g. YouTube video id).
    pub video_id: String,
    /// The video title as reported by the source.
    pub title: String,
    /// The channel or uploader name.
    pub channel: String,
    /// Duration in seconds, if known.
    pub duration_secs: Option<u64>,
    /// Thumbnail URL, if any.
    pub thumbnail_url: Option<String>,
    /// Which format to download with.
    pub format_choice: FormatChoice,
    /// Directory the file will be written into.
    pub download_dir: PathBuf,
    /// yt-dlp output template for the filename.
    pub filename_template: String,
}

/// A download as tracked by Amunduh.
#[derive(Debug, Clone, PartialEq)]
pub struct Download {
    /// Database row identifier.
    pub id: DownloadId,
    /// The video's platform id (e.g. YouTube video id).
    pub video_id: String,
    /// The video title as reported by the source.
    pub title: String,
    /// The channel or uploader name.
    pub channel: String,
    /// Duration in seconds, if known.
    pub duration_secs: Option<u64>,
    /// Thumbnail URL, if any.
    pub thumbnail_url: Option<String>,
    /// Which format to download with.
    pub format_choice: FormatChoice,
    /// Directory the file is written into.
    pub download_dir: PathBuf,
    /// yt-dlp output template for the filename.
    pub filename_template: String,
    /// Current Download State.
    pub state: DownloadState,
    /// Error message if [`DownloadState::Failed`].
    pub error_message: Option<String>,
    /// Output file path once known.
    pub output_path: Option<PathBuf>,
    /// Speed statistics once the download finished.
    pub speed_summary: Option<SpeedSummary>,
    /// Unix epoch milliseconds when the row was created.
    pub created_at_ms: i64,
    /// Unix epoch milliseconds of the last update.
    pub updated_at_ms: i64,
    /// Unix epoch milliseconds when it finished, if it has.
    pub finished_at_ms: Option<i64>,
}

/// Milliseconds since the Unix epoch, the timestamp unit used for Downloads.
pub fn now_ms() -> i64 {
    let since_epoch = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("the system clock is set after 1970");
    i64::try_from(since_epoch.as_millis()).expect("milliseconds since 1970 fit in i64")
}

/// Logs a Download State change; spec §9 asks for every state change in the log.
pub fn log_state_change(id: DownloadId, from: DownloadState, to: DownloadState, reason: &str) {
    tracing::info!(
        download = id.0,
        from = from.as_str(),
        to = to.as_str(),
        reason,
        "download state changed"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
