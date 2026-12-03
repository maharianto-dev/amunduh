//! Validating a Tool binary by running it with its version flag.

use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::process::{RunError, run_with_timeout};

/// How long a Tool gets to answer its version flag.
pub const VERSION_TIMEOUT: Duration = Duration::from_secs(10);

/// Errors from validating a Tool binary.
#[derive(Debug, thiserror::Error)]
pub enum ToolError {
    /// The process could not be spawned.
    #[error("couldn't run {}: {source}", path.display())]
    Spawn {
        /// Path of the binary that was attempted.
        path: PathBuf,
        /// Underlying I/O error from spawning.
        #[source]
        source: std::io::Error,
    },
    /// The process exited with a non-zero status.
    #[error("{} {flag} failed ({status}): {stderr}", path.display())]
    Failed {
        /// Path of the binary that was run.
        path: PathBuf,
        /// The version flag that was passed.
        flag: &'static str,
        /// Exit status of the process.
        status: std::process::ExitStatus,
        /// Trimmed stderr output.
        stderr: String,
    },
    /// The process succeeded but printed no version line.
    #[error("{} {flag} printed no version", path.display())]
    NoVersion {
        /// Path of the binary that was run.
        path: PathBuf,
        /// The version flag that was passed.
        flag: &'static str,
    },
    /// The process did not exit within the timeout and was killed.
    #[error(
        "{} {flag} didn't answer within {} seconds",
        path.display(),
        timeout.as_secs()
    )]
    TimedOut {
        /// Path of the binary that was run.
        path: PathBuf,
        /// The version flag that was passed.
        flag: &'static str,
        /// How long we waited before killing it.
        timeout: Duration,
    },
    /// Reading the process output failed.
    #[error("couldn't read the output of {} {flag}: {source}", path.display())]
    Read {
        /// Path of the binary that was run.
        path: PathBuf,
        /// The version flag that was passed.
        flag: &'static str,
        /// Underlying I/O error.
        #[source]
        source: std::io::Error,
    },
}

/// Run `<path> <flag>` and return the first non-empty stdout line, trimmed.
pub fn check_version(path: &Path, flag: &'static str) -> Result<String, ToolError> {
    check_version_within(path, flag, VERSION_TIMEOUT)
}

/// Like [`check_version`] but with an explicit timeout; a binary that does not
/// exit within `timeout` is killed and reported as [`ToolError::TimedOut`].
pub(crate) fn check_version_within(
    path: &Path,
    flag: &'static str,
    timeout: Duration,
) -> Result<String, ToolError> {
    let output = crate::runtime::block_on(run_with_timeout(path, &[flag], timeout)).map_err(
        |err| match err {
            RunError::Spawn { source, .. } => ToolError::Spawn {
                path: path.to_path_buf(),
                source,
            },
            RunError::TimedOut { timeout, .. } => ToolError::TimedOut {
                path: path.to_path_buf(),
                flag,
                timeout,
            },
            RunError::Read { source, .. } => ToolError::Read {
                path: path.to_path_buf(),
                flag,
                source,
            },
        },
    )?;

    if !output.status.success() {
        return Err(ToolError::Failed {
            path: path.to_path_buf(),
            flag,
            status: output.status,
            stderr: String::from_utf8_lossy(&output.stderr).trim().to_string(),
        });
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    stdout
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map(str::to_string)
        .ok_or(ToolError::NoVersion {
            path: path.to_path_buf(),
            flag,
        })
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use crate::test_support::{exec_lock, script};
    use tempfile::TempDir;

    #[test]
    fn returns_first_stdout_line() {
        let _lock = exec_lock();
        let dir = TempDir::new().unwrap();
        let bin = script(
            dir.path(),
            "tool",
            "echo; echo '  2026.11.01  '; echo second",
        );
        assert_eq!(check_version(&bin, "--version").unwrap(), "2026.11.01");
    }

    #[test]
    fn passes_the_given_flag() {
        let _lock = exec_lock();
        let dir = TempDir::new().unwrap();
        let bin = script(
            dir.path(),
            "tool",
            "[ \"$1\" = \"-version\" ] && echo ok 1 || exit 8",
        );
        assert_eq!(check_version(&bin, "-version").unwrap(), "ok 1");
    }

    #[test]
    fn nonzero_exit_is_failed_with_stderr() {
        let _lock = exec_lock();
        let dir = TempDir::new().unwrap();
        let bin = script(dir.path(), "tool", "echo boom >&2; exit 3");
        match check_version(&bin, "--version").unwrap_err() {
            ToolError::Failed { stderr, .. } => assert_eq!(stderr, "boom"),
            other => panic!("expected Failed, got {other:?}"),
        }
    }

    #[test]
    fn missing_binary_is_spawn_error() {
        let _lock = exec_lock();
        let dir = TempDir::new().unwrap();
        match check_version(&dir.path().join("nope"), "--version").unwrap_err() {
            ToolError::Spawn { .. } => {}
            other => panic!("expected Spawn, got {other:?}"),
        }
    }

    #[test]
    fn empty_output_is_no_version() {
        let _lock = exec_lock();
        let dir = TempDir::new().unwrap();
        let bin = script(dir.path(), "tool", "exit 0");
        match check_version(&bin, "--version").unwrap_err() {
            ToolError::NoVersion { .. } => {}
            other => panic!("expected NoVersion, got {other:?}"),
        }
    }

    #[test]
    fn hanging_binary_times_out() {
        let _lock = exec_lock();
        let dir = TempDir::new().unwrap();
        let bin = script(dir.path(), "tool", "sleep 30");
        match check_version_within(&bin, "--version", Duration::from_millis(300)).unwrap_err() {
            ToolError::TimedOut { path, timeout, .. } => {
                assert_eq!(path, bin);
                assert_eq!(timeout, Duration::from_millis(300));
            }
            other => panic!("expected TimedOut, got {other:?}"),
        }
    }
}
