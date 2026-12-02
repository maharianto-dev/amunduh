//! Running a Tool binary with a timeout.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::{Duration, Instant};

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
    /// The process could not be spawned (or waited on).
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

/// Runs `program args...` (via `super::tool_command`, stdout/stderr piped), reading both pipes on
/// threads; kills and reaps the process if it doesn't exit within `timeout`.
/// Does NOT check the exit status: callers decide what a non-zero status means.
pub fn run_with_timeout(
    program: &Path,
    args: &[&str],
    timeout: Duration,
) -> Result<RunOutput, RunError> {
    let mut child = super::tool_command(program)
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|source| RunError::Spawn {
            program: program.to_path_buf(),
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
                return Err(RunError::Spawn {
                    program: program.to_path_buf(),
                    source,
                });
            }
        }
        if Instant::now() >= deadline {
            // The process hung; kill it and report the timeout.
            if let Err(err) = child.kill() {
                tracing::warn!("failed to kill hung process {}: {err}", program.display());
            }
            if let Err(err) = child.wait() {
                tracing::warn!("failed to reap killed process {}: {err}", program.display());
            }
            return Err(RunError::TimedOut {
                program: program.to_path_buf(),
                timeout,
            });
        }
        std::thread::sleep(Duration::from_millis(20));
    };

    let stdout = match stdout_thread.join().expect("reader thread panicked") {
        Ok(buf) => buf,
        Err(source) => {
            return Err(RunError::Read {
                program: program.to_path_buf(),
                source,
            });
        }
    };
    let stderr = match stderr_thread.join().expect("reader thread panicked") {
        Ok(buf) => buf,
        Err(source) => {
            return Err(RunError::Read {
                program: program.to_path_buf(),
                source,
            });
        }
    };

    Ok(RunOutput {
        status,
        stdout,
        stderr,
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
        let output = run_with_timeout(&bin, &[], Duration::from_secs(10)).unwrap();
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
        match run_with_timeout(&bin, &[], timeout).unwrap_err() {
            RunError::TimedOut { timeout: got, .. } => assert_eq!(got, timeout),
            other => panic!("expected TimedOut, got {other:?}"),
        }
    }
}
