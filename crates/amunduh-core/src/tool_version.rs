//! Validating a Tool binary by running it with `--version`.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::{Duration, Instant};

/// How long a Tool gets to answer `--version`.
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
    #[error("{} --version failed ({status}): {stderr}", path.display())]
    Failed {
        /// Path of the binary that was run.
        path: PathBuf,
        /// Exit status of the process.
        status: std::process::ExitStatus,
        /// Trimmed stderr output.
        stderr: String,
    },
    /// The process succeeded but printed no version line.
    #[error("{} --version printed no version", path.display())]
    NoVersion {
        /// Path of the binary that was run.
        path: PathBuf,
    },
    /// The process did not exit within the timeout and was killed.
    #[error(
        "{} --version didn't answer within {} seconds",
        path.display(),
        timeout.as_secs()
    )]
    TimedOut {
        /// Path of the binary that was run.
        path: PathBuf,
        /// How long we waited before killing it.
        timeout: Duration,
    },
    /// Reading the process output failed.
    #[error("couldn't read the output of {} --version: {source}", path.display())]
    Read {
        /// Path of the binary that was run.
        path: PathBuf,
        /// Underlying I/O error.
        #[source]
        source: std::io::Error,
    },
}

/// Run `<path> --version` and return the first non-empty stdout line, trimmed.
pub fn check_version(path: &Path) -> Result<String, ToolError> {
    check_version_within(path, VERSION_TIMEOUT)
}

/// Like [`check_version`] but with an explicit timeout; a binary that does not
/// exit within `timeout` is killed and reported as [`ToolError::TimedOut`].
pub(crate) fn check_version_within(path: &Path, timeout: Duration) -> Result<String, ToolError> {
    let mut child = crate::process::tool_command(path)
        .arg("--version")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|source| ToolError::Spawn {
            path: path.to_path_buf(),
            source,
        })?;

    // Read the pipes on separate threads so a full pipe buffer can never
    // deadlock while we wait for the process to exit.
    let mut stdout_pipe = child.stdout.take().expect("stdout is piped");
    let mut stderr_pipe = child.stderr.take().expect("stderr is piped");
    let stdout_thread = std::thread::spawn(move || -> std::io::Result<Vec<u8>> {
        let mut buf = Vec::new();
        stdout_pipe.read_to_end(&mut buf)?;
        Ok(buf)
    });
    let stderr_thread = std::thread::spawn(move || -> std::io::Result<Vec<u8>> {
        let mut buf = Vec::new();
        stderr_pipe.read_to_end(&mut buf)?;
        Ok(buf)
    });

    // Poll for exit until the deadline.
    let deadline = Instant::now() + timeout;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => {}
            Err(source) => {
                return Err(ToolError::Spawn {
                    path: path.to_path_buf(),
                    source,
                });
            }
        }
        if Instant::now() >= deadline {
            // The binary hung on `--version`; kill it and report the timeout.
            if let Err(err) = child.kill() {
                tracing::warn!(
                    "failed to kill hung --version process {}: {err}",
                    path.display()
                );
            }
            if let Err(err) = child.wait() {
                tracing::warn!(
                    "failed to reap killed --version process {}: {err}",
                    path.display()
                );
            }
            return Err(ToolError::TimedOut {
                path: path.to_path_buf(),
                timeout,
            });
        }
        std::thread::sleep(Duration::from_millis(20));
    };

    let stdout = match stdout_thread.join().expect("reader thread panicked") {
        Ok(buf) => buf,
        Err(source) => {
            return Err(ToolError::Read {
                path: path.to_path_buf(),
                source,
            });
        }
    };
    let stderr = match stderr_thread.join().expect("reader thread panicked") {
        Ok(buf) => buf,
        Err(source) => {
            return Err(ToolError::Read {
                path: path.to_path_buf(),
                source,
            });
        }
    };

    if !status.success() {
        return Err(ToolError::Failed {
            path: path.to_path_buf(),
            status,
            stderr: String::from_utf8_lossy(&stderr).trim().to_string(),
        });
    }

    let stdout = String::from_utf8_lossy(&stdout);
    stdout
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map(str::to_string)
        .ok_or(ToolError::NoVersion {
            path: path.to_path_buf(),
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
        assert_eq!(check_version(&bin).unwrap(), "2026.11.01");
    }

    #[test]
    fn nonzero_exit_is_failed_with_stderr() {
        let _lock = exec_lock();
        let dir = TempDir::new().unwrap();
        let bin = script(dir.path(), "tool", "echo boom >&2; exit 3");
        match check_version(&bin).unwrap_err() {
            ToolError::Failed { stderr, .. } => assert_eq!(stderr, "boom"),
            other => panic!("expected Failed, got {other:?}"),
        }
    }

    #[test]
    fn missing_binary_is_spawn_error() {
        let _lock = exec_lock();
        let dir = TempDir::new().unwrap();
        match check_version(&dir.path().join("nope")).unwrap_err() {
            ToolError::Spawn { .. } => {}
            other => panic!("expected Spawn, got {other:?}"),
        }
    }

    #[test]
    fn empty_output_is_no_version() {
        let _lock = exec_lock();
        let dir = TempDir::new().unwrap();
        let bin = script(dir.path(), "tool", "exit 0");
        match check_version(&bin).unwrap_err() {
            ToolError::NoVersion { .. } => {}
            other => panic!("expected NoVersion, got {other:?}"),
        }
    }

    #[test]
    fn hanging_binary_times_out() {
        let _lock = exec_lock();
        let dir = TempDir::new().unwrap();
        let bin = script(dir.path(), "tool", "sleep 30");
        match check_version_within(&bin, Duration::from_millis(300)).unwrap_err() {
            ToolError::TimedOut { path, timeout } => {
                assert_eq!(path, bin);
                assert_eq!(timeout, Duration::from_millis(300));
            }
            other => panic!("expected TimedOut, got {other:?}"),
        }
    }
}
