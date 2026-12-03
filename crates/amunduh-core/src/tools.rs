//! Resolving a Tool: a user-set Tool Path always wins; otherwise Auto-Detect searches the PATH.

use std::ffi::OsStr;
use std::fmt;
use std::path::{Path, PathBuf};

use crate::tool_version::check_version;

/// A program the app shells out to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tool {
    /// The video downloader (`yt-dlp`).
    YtDlp,
    /// The media encoder/decoder (`ffmpeg`).
    Ffmpeg,
}

impl Tool {
    /// Every tool the app can resolve.
    pub const ALL: [Tool; 2] = [Self::YtDlp, Self::Ffmpeg];

    /// The binary name Auto-Detect looks for on the search path.
    pub fn binary_name(self) -> &'static str {
        match self {
            Self::YtDlp => "yt-dlp",
            Self::Ffmpeg => "ffmpeg",
        }
    }

    /// The flag that makes the tool print its version and exit 0.
    pub fn version_flag(self) -> &'static str {
        match self {
            Self::YtDlp => "--version",
            Self::Ffmpeg => "-version",
        }
    }

    /// The stable string form used in settings storage.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::YtDlp => "yt_dlp",
            Self::Ffmpeg => "ffmpeg",
        }
    }
}

impl fmt::Display for Tool {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.binary_name())
    }
}

/// Where a resolved Tool Path came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolSource {
    /// Found by Auto-Detect on the search path.
    AutoDetect,
    /// Set by the user in settings.
    UserSet,
}

/// The outcome of resolving a Tool.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToolStatus {
    /// A working binary was found and validated with its version flag.
    Ready {
        /// Path to the binary that will be used.
        path: PathBuf,
        /// First line of its version flag output.
        version: String,
        /// Where the path came from.
        source: ToolSource,
    },
    /// No user-set path and Auto-Detect found nothing on the search path.
    Missing,
    /// A candidate path exists but failed validation; it is still reported (never silently replaced).
    Invalid {
        /// The path that failed validation.
        path: PathBuf,
        /// Where the path came from.
        source: ToolSource,
        /// `ToolError` rendered as a string.
        error: String,
    },
    /// Detection itself failed (e.g. the saved Tool Path couldn't be read); no path is known.
    DetectionFailed {
        /// What went wrong, for display.
        error: String,
    },
}

impl ToolStatus {
    /// Whether this status is [`ToolStatus::Ready`].
    pub fn is_ready(&self) -> bool {
        matches!(self, Self::Ready { .. })
    }
}

/// Decide a Tool's status. A user-set path always wins — even when invalid it is reported as
/// [`ToolStatus::Invalid`] and never replaced by Auto-Detect. Otherwise Auto-Detect searches
/// `search_path` for the tool's binary name; the first hit is validated with `check_version`.
pub fn resolve(tool: Tool, user_path: Option<&Path>, search_path: &OsStr) -> ToolStatus {
    match user_path {
        Some(path) => validate(tool, path, ToolSource::UserSet),
        None => match which::which_in_global(tool.binary_name(), Some(search_path)) {
            Ok(mut candidates) => match candidates.next() {
                Some(found) => validate(tool, &found, ToolSource::AutoDetect),
                None => missing(tool),
            },
            // `which` reports not-found as an error; that is the one place it maps to Missing.
            Err(which::Error::CannotFindBinaryPath) => missing(tool),
            Err(e) => {
                let error = format!("couldn't search for {tool}: {e}");
                tracing::error!(%tool, %error, "tool detection failed");
                ToolStatus::DetectionFailed { error }
            }
        },
    }
}

fn validate(tool: Tool, path: &Path, source: ToolSource) -> ToolStatus {
    match check_version(path, tool.version_flag()) {
        Ok(version) => {
            tracing::info!(%tool, path = %path.display(), %version, "tool ready");
            ToolStatus::Ready {
                path: path.to_path_buf(),
                version,
                source,
            }
        }
        Err(error) => {
            let error = error.to_string();
            tracing::warn!(%tool, path = %path.display(), %error, "tool invalid");
            ToolStatus::Invalid {
                path: path.to_path_buf(),
                source,
                error,
            }
        }
    }
}

fn missing(tool: Tool) -> ToolStatus {
    tracing::warn!(%tool, "tool not found on search path");
    ToolStatus::Missing
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use crate::test_support::{exec_lock, script};
    use tempfile::TempDir;

    #[test]
    fn user_set_path_wins_over_auto_detect() {
        let _lock = exec_lock();
        let search = TempDir::new().unwrap();
        let user_dir = TempDir::new().unwrap();
        script(search.path(), "yt-dlp", "echo auto 1.0");
        let user = script(user_dir.path(), "yt-dlp", "echo user 2.0");

        let status = resolve(Tool::YtDlp, Some(&user), search.path().as_os_str());

        assert_eq!(
            status,
            ToolStatus::Ready {
                path: user,
                version: "user 2.0".to_string(),
                source: ToolSource::UserSet,
            }
        );
    }

    #[test]
    fn auto_detect_finds_tool_on_search_path() {
        let _lock = exec_lock();
        let search = TempDir::new().unwrap();
        script(search.path(), "yt-dlp", "echo 2026.11.01");

        let status = resolve(Tool::YtDlp, None, search.path().as_os_str());

        assert_eq!(
            status,
            ToolStatus::Ready {
                path: search.path().join("yt-dlp"),
                version: "2026.11.01".to_string(),
                source: ToolSource::AutoDetect,
            }
        );
    }

    #[test]
    fn auto_detect_validates_ffmpeg_with_single_dash_version() {
        let _lock = exec_lock();
        let search = TempDir::new().unwrap();
        script(
            search.path(),
            "ffmpeg",
            "[ \"$1\" = \"-version\" ] && echo 'ffmpeg version n9.1' || { echo bad >&2; exit 8; }",
        );

        let status = resolve(Tool::Ffmpeg, None, search.path().as_os_str());

        assert_eq!(
            status,
            ToolStatus::Ready {
                path: search.path().join("ffmpeg"),
                version: "ffmpeg version n9.1".to_string(),
                source: ToolSource::AutoDetect,
            }
        );
    }

    #[test]
    fn missing_when_not_on_search_path() {
        let _lock = exec_lock();
        let search = TempDir::new().unwrap();

        let status = resolve(Tool::YtDlp, None, search.path().as_os_str());

        assert_eq!(status, ToolStatus::Missing);
    }

    #[test]
    fn failed_version_is_reported_invalid() {
        let _lock = exec_lock();
        let dir = TempDir::new().unwrap();
        let user = script(dir.path(), "yt-dlp", "echo boom >&2; exit 3");

        let status = resolve(Tool::YtDlp, Some(&user), dir.path().as_os_str());

        match status {
            ToolStatus::Invalid { source, error, .. } => {
                assert_eq!(source, ToolSource::UserSet);
                assert!(error.contains("boom"), "error: {error}");
            }
            other => panic!("expected Invalid, got {other:?}"),
        }
    }

    #[test]
    fn invalid_user_path_does_not_fall_back_to_auto_detect() {
        let _lock = exec_lock();
        let search = TempDir::new().unwrap();
        script(search.path(), "yt-dlp", "echo 2026.11.01");
        let user = search.path().join("no-such-tool");

        let status = resolve(Tool::YtDlp, Some(&user), search.path().as_os_str());

        match status {
            ToolStatus::Invalid { path, source, .. } => {
                assert_eq!(path, user);
                assert_eq!(source, ToolSource::UserSet);
            }
            other => panic!("expected Invalid, got {other:?}"),
        }
    }
}
