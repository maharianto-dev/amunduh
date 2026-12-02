//! Parse one line of yt-dlp download stdout.

use std::path::PathBuf;

/// Prefix of the lines printed by our `--progress-template`.
pub const PROGRESS_PREFIX: &str = "amunduh-progress ";
/// Prefix of the line printed by our `--print after_move:` template.
pub const FILEPATH_PREFIX: &str = "amunduh-filepath ";

const DESTINATION_PREFIX: &str = "[download] Destination: ";
const MERGER_PREFIX: &str = "[Merger] ";
const ALREADY_SUFFIX: &str = " has already been downloaded";

/// One progress update. `NA` values are `None`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Progress {
    /// Bytes downloaded so far in the current file.
    pub downloaded_bytes: u64,
    /// Total size of the current file: `total_bytes`, else `total_bytes_estimate`.
    pub total_bytes: Option<u64>,
    /// Current speed in bytes per second.
    pub speed_bps: Option<f64>,
    /// Estimated seconds left for the current file.
    pub eta_secs: Option<u64>,
}

impl Progress {
    /// Percent of the current file done (0..=100), when the total is known and non-zero.
    pub fn percent(&self) -> Option<f64> {
        match self.total_bytes {
            Some(total) if total > 0 => Some(self.downloaded_bytes as f64 * 100.0 / total as f64),
            _ => None,
        }
    }
}

/// What one stdout line means.
#[derive(Debug, Clone, PartialEq)]
pub enum OutputLine {
    /// A progress update.
    Progress(Progress),
    /// yt-dlp started writing a file (a new download Stage).
    Destination(PathBuf),
    /// ffmpeg started Merging.
    Merging,
    /// The file already existed; yt-dlp skipped the download.
    AlreadyDownloaded,
    /// The final output path.
    FilePath(PathBuf),
    /// Anything else (informational).
    Other,
}

/// A progress line whose fields could not be read.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
#[error("unreadable progress line: {line}")]
pub struct BadProgressLine {
    /// The line as received.
    pub line: String,
}

/// Parses one stdout line (without the trailing newline).
pub fn parse_line(line: &str) -> Result<OutputLine, BadProgressLine> {
    if let Some(rest) = line.strip_prefix(PROGRESS_PREFIX) {
        return parse_progress(rest).ok_or_else(|| BadProgressLine {
            line: line.to_string(),
        });
    }
    if let Some(path) = line.strip_prefix(FILEPATH_PREFIX) {
        return Ok(OutputLine::FilePath(PathBuf::from(path)));
    }
    if let Some(path) = line.strip_prefix(DESTINATION_PREFIX) {
        return Ok(OutputLine::Destination(PathBuf::from(path)));
    }
    if line.starts_with(MERGER_PREFIX) {
        return Ok(OutputLine::Merging);
    }
    if line.starts_with("[download] ") && line.ends_with(ALREADY_SUFFIX) {
        return Ok(OutputLine::AlreadyDownloaded);
    }
    Ok(OutputLine::Other)
}

/// `status downloaded total estimate speed eta`; returns None when malformed.
fn parse_progress(rest: &str) -> Option<OutputLine> {
    let fields: Vec<&str> = rest.split(' ').collect();
    let [_status, downloaded, total, estimate, speed, eta] = fields.as_slice() else {
        return None;
    };
    // NA downloaded bytes is malformed: the second `?` returns None.
    let downloaded_bytes = number(downloaded)?? as u64;
    let total_bytes = number(total)?.or(number(estimate)?).map(|t| t as u64);
    let speed_bps = number(speed)?;
    let eta_secs = number(eta)?.map(|e| e as u64);
    Some(OutputLine::Progress(Progress {
        downloaded_bytes,
        total_bytes,
        speed_bps,
        eta_secs,
    }))
}

/// `NA` -> Some(None); a number -> Some(Some(n)); anything else -> None (malformed).
fn number(field: &str) -> Option<Option<f64>> {
    if field == "NA" {
        return Some(None);
    }
    field.parse::<f64>().ok().map(Some)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn na_fields_are_none_and_estimate_is_used() {
        let line = "amunduh-progress downloading 1024 NA 4096.0 NA NA";
        let Ok(OutputLine::Progress(p)) = parse_line(line) else {
            panic!("not progress")
        };
        assert_eq!(p.downloaded_bytes, 1024);
        assert_eq!(p.total_bytes, Some(4096));
        assert_eq!(p.speed_bps, None);
        assert_eq!(p.percent(), Some(25.0));
    }

    #[test]
    fn malformed_progress_is_an_error() {
        assert!(parse_line("amunduh-progress downloading x 1 NA NA NA").is_err());
        assert!(parse_line("amunduh-progress downloading 1").is_err());
    }
}
