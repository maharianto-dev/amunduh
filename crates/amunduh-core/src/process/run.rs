//! Running a Tool binary with a timeout.

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

/// Captured result of a finished process.
#[derive(Debug)]
pub struct RunOutput {
    /// Exit status of the process.
    pub status: std::process::ExitStatus,
    /// Everything the process wrote to stdout.
    pub stdout: Vec<u8>,
    /// Everything the process wrote to stderr.
    pub stderr: Vec<u8>,
}

/// Errors from running a process with a timeout.
#[derive(Debug, thiserror::Error)]
pub enum RunError {
    /// The process could not be spawned.
    #[error("couldn't run {}: {source}", program.display())]
    Spawn {
        /// Path of the binary that was attempted.
        program: PathBuf,
        /// Underlying I/O error.
        #[source]
        source: std::io::Error,
    },
    /// The process did not exit within the timeout and was killed.
    #[error("{} didn't finish within {} seconds", program.display(), timeout.as_secs())]
    TimedOut {
        /// Path of the binary that was run.
        program: PathBuf,
        /// How long we waited before killing it.
        timeout: Duration,
    },
    /// Reading the process output failed.
    #[error("couldn't read the output of {}: {source}", program.display())]
    Read {
        /// Path of the binary that was run.
        program: PathBuf,
        /// Underlying I/O error.
        #[source]
        source: std::io::Error,
    },
}

/// Runs `program args...` (via `super::tool_command`, stdout/stderr piped).
/// Kills the process if it doesn't exit within `timeout`, via `kill_on_drop`.
/// Does NOT check the exit status: callers decide what a non-zero status means.
pub async fn run_with_timeout(
    program: &Path,
    args: &[&str],
    timeout: Duration,
) -> Result<RunOutput, RunError> {
    let mut command = tokio::process::Command::from(super::tool_command(program));
    command
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        // Dropping the child on timeout kills it; tokio reaps it in the background.
        .kill_on_drop(true);
    let child = command.spawn().map_err(|source| RunError::Spawn {
        program: program.to_path_buf(),
        source,
    })?;
    // wait_with_output reads both pipes while waiting, so a full pipe can't deadlock.
    let output = match tokio::time::timeout(timeout, child.wait_with_output()).await {
        Ok(Ok(output)) => output,
        Ok(Err(source)) => {
            return Err(RunError::Read {
                program: program.to_path_buf(),
                source,
            });
        }
        Err(_elapsed) => {
            tracing::warn!(
                "{} didn't finish within {} seconds; killed",
                program.display(),
                timeout.as_secs()
            );
            return Err(RunError::TimedOut {
                program: program.to_path_buf(),
                timeout,
            });
        }
    };
    Ok(RunOutput {
        status: output.status,
        stdout: output.stdout,
        stderr: output.stderr,
    })
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use crate::test_support::{exec_lock, script};
    use tempfile::TempDir;

    #[test]
    fn captures_output_and_exit_status() {
        let _lock = exec_lock();
        let dir = TempDir::new().unwrap();
        let bin = script(dir.path(), "tool", "echo out; echo err >&2; exit 4");
        let output =
            crate::runtime::block_on(run_with_timeout(&bin, &[], Duration::from_secs(10))).unwrap();
        assert_eq!(output.stdout, b"out\n");
        assert_eq!(output.stderr, b"err\n");
        assert_eq!(output.status.code(), Some(4));
    }

    #[test]
    fn hanging_process_times_out() {
        let _lock = exec_lock();
        let dir = TempDir::new().unwrap();
        let bin = script(dir.path(), "tool", "sleep 30");
        let timeout = Duration::from_millis(300);
        match crate::runtime::block_on(run_with_timeout(&bin, &[], timeout)).unwrap_err() {
            RunError::TimedOut { timeout: got, .. } => assert_eq!(got, timeout),
            other => panic!("expected TimedOut, got {other:?}"),
        }
    }

    #[test]
    fn kill_does_not_wait_for_child() {
        let _lock = exec_lock();
        let dir = TempDir::new().unwrap();
        let bin = script(dir.path(), "tool", "sleep 30");
        let started = std::time::Instant::now();
        let err = crate::runtime::block_on(run_with_timeout(&bin, &[], Duration::from_millis(300)))
            .unwrap_err();
        assert!(matches!(err, RunError::TimedOut { .. }));
        assert!(
            started.elapsed() < Duration::from_secs(5),
            "killing the child should not wait for it to finish"
        );
    }
}
