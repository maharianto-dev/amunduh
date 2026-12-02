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

    /// Whether a Download in this state is shown in the Queue: Queued,
    /// Downloading, Failed or Cancelled (everything but Done).
    pub fn in_queue(self) -> bool {
        self != Self::Done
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

/// Whether `new` asks for the same Video and Format Choice as a Download
/// already in the Queue (spec §7); Done Downloads don't count.
pub fn is_duplicate(queue: &[Download], new: &NewDownload) -> bool {
    queue.iter().any(|d| {
        d.state.in_queue() && d.video_id == new.video_id && d.format_choice == new.format_choice
    })
}

#[cfg(test)]
mod tests {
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
}
