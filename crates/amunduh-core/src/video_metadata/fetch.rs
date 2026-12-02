//! Fetches Video Metadata by running `yt-dlp -J` on a video's URL.

use std::path::Path;
use std::time::Duration;

use crate::process::{RunError, RunOutput, run_with_timeout};
use crate::video_id::VideoId;
use crate::video_metadata::{MetadataError, VideoMetadata, parse};

/// How long yt-dlp gets to report Video Metadata.
pub const FETCH_TIMEOUT: Duration = Duration::from_secs(60);

/// Errors from fetching Video Metadata with yt-dlp.
#[derive(Debug, thiserror::Error)]
pub enum FetchError {
    /// yt-dlp couldn't be run, hung, or its output couldn't be read.
    #[error(transparent)]
    Run(#[from] RunError),
    /// yt-dlp exited unsuccessfully; `message` is what yt-dlp said.
    #[error("{message}")]
    Failed {
        /// What yt-dlp said, taken from its stderr.
        message: String,
    },
    /// yt-dlp succeeded but its JSON didn't parse.
    #[error(transparent)]
    Parse(#[from] MetadataError),
}

/// Asynchronously runs `yt-dlp -J --no-playlist -- https://www.youtube.com/watch?v=<id>` and parses the result.
pub async fn fetch(ytdlp: &Path, id: &VideoId) -> Result<VideoMetadata, FetchError> {
    fetch_within(ytdlp, id, FETCH_TIMEOUT).await
}

/// Asynchronously runs yt-dlp with an explicit timeout and parses its output.
pub(crate) async fn fetch_within(
    ytdlp: &Path,
    id: &VideoId,
    timeout: Duration,
) -> Result<VideoMetadata, FetchError> {
    let url = format!("https://www.youtube.com/watch?v={}", id.as_str());
    let args = ["-J", "--no-playlist", "--", &url];
    let out = run_with_timeout(ytdlp, &args, timeout).await?;
    if !out.status.success() {
        return Err(FetchError::Failed {
            message: failure_message(&out),
        });
    }
    Ok(parse(&String::from_utf8_lossy(&out.stdout))?)
}

/// Builds the `Failed` message from yt-dlp's stderr and exit status.
fn failure_message(out: &RunOutput) -> String {
    let stderr = String::from_utf8_lossy(&out.stderr);
    let error_lines: Vec<&str> = stderr
        .lines()
        .map(str::trim)
        .filter(|line| line.starts_with("ERROR:"))
        .collect();
    if !error_lines.is_empty() {
        return error_lines.join("\n");
    }
    let trimmed = stderr.trim();
    if trimmed.is_empty() {
        format!("yt-dlp exited with {}", out.status)
    } else {
        trimmed.to_owned()
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use crate::test_support::{exec_lock, script};
    use std::fs;

    const FIXTURE: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/ytdlp-J-jNQXAC9IVRw.json"
    );

    fn id() -> VideoId {
        crate::video_id::parse("jNQXAC9IVRw").unwrap()
    }

    #[test]
    fn parses_fixture_metadata() {
        let _lock = exec_lock();
        let dir = tempfile::tempdir().unwrap();
        let ytdlp = script(dir.path(), "ytdlp", &format!("cat '{FIXTURE}'"));
        let meta = crate::runtime::block_on(fetch(&ytdlp, &id())).unwrap();
        assert_eq!(meta.title, "Me at the zoo");
    }

    #[test]
    fn passes_expected_args() {
        let _lock = exec_lock();
        let dir = tempfile::tempdir().unwrap();
        let args_file = dir.path().join("args.txt");
        let body = format!(
            "printf '%s\\n' \"$@\" > '{}'; cat '{FIXTURE}'",
            args_file.display()
        );
        let ytdlp = script(dir.path(), "ytdlp", &body);
        crate::runtime::block_on(fetch(&ytdlp, &id())).unwrap();
        let args_text = fs::read_to_string(&args_file).unwrap();
        let args: Vec<&str> = args_text.lines().collect();
        assert_eq!(
            args,
            [
                "-J",
                "--no-playlist",
                "--",
                "https://www.youtube.com/watch?v=jNQXAC9IVRw"
            ]
        );
    }

    #[test]
    fn surfaces_ytdlp_error_line() {
        let _lock = exec_lock();
        let dir = tempfile::tempdir().unwrap();
        let ytdlp = script(
            dir.path(),
            "ytdlp",
            "echo 'WARNING: slow' >&2; echo 'ERROR: [youtube] jNQXAC9IVRw: Private video' >&2; exit 1",
        );
        match crate::runtime::block_on(fetch(&ytdlp, &id())).unwrap_err() {
            FetchError::Failed { message } => {
                assert_eq!(message, "ERROR: [youtube] jNQXAC9IVRw: Private video")
            }
            other => panic!("unexpected error: {other:?}"),
        }
    }

    #[test]
    fn reports_exit_status_when_no_stderr() {
        let _lock = exec_lock();
        let dir = tempfile::tempdir().unwrap();
        let ytdlp = script(dir.path(), "ytdlp", "exit 2");
        match crate::runtime::block_on(fetch(&ytdlp, &id())).unwrap_err() {
            FetchError::Failed { message } => assert!(message.starts_with("yt-dlp exited with")),
            other => panic!("unexpected error: {other:?}"),
        }
    }

    #[test]
    fn parse_error_on_bad_json() {
        let _lock = exec_lock();
        let dir = tempfile::tempdir().unwrap();
        let ytdlp = script(dir.path(), "ytdlp", "echo 'not json'");
        assert!(matches!(
            crate::runtime::block_on(fetch(&ytdlp, &id())).unwrap_err(),
            FetchError::Parse(_)
        ));
    }

    #[test]
    fn times_out_on_hung_ytdlp() {
        let _lock = exec_lock();
        let dir = tempfile::tempdir().unwrap();
        let ytdlp = script(dir.path(), "ytdlp", "sleep 30");
        let err = crate::runtime::block_on(fetch_within(&ytdlp, &id(), Duration::from_millis(300)))
            .unwrap_err();
        assert!(matches!(err, FetchError::Run(RunError::TimedOut { .. })));
    }
}
