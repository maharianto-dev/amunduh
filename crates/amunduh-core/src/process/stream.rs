//! Running a Tool while reading its output line by line.

use std::ffi::OsString;
use std::path::Path;
use std::process::{ExitStatus, Stdio};

#[cfg(unix)]
use process_wrap::tokio::ProcessGroup;
use process_wrap::tokio::{ChildWrapper, CommandWrap, KillOnDrop};
#[cfg(windows)]
use process_wrap::tokio::{CreationFlags, JobObject};
use tokio::io::{AsyncBufReadExt, AsyncRead, BufReader};
use tokio::sync::mpsc;

use super::RunError;

/// One line from a running process, without the trailing newline.
#[derive(Debug)]
pub enum StreamLine {
    /// A line written to stdout.
    Stdout(String),
    /// A line written to stderr.
    Stderr(String),
    /// Reading one of the pipes failed; no more lines come from it.
    ReadFailed(std::io::Error),
}

/// A spawned process whose output arrives through [`StreamingChild::next_line`].
#[derive(Debug)]
pub struct StreamingChild {
    child: Box<dyn ChildWrapper>,
    lines: mpsc::UnboundedReceiver<StreamLine>,
}

/// Spawns `program args...` with piped stdout/stderr. Must be called inside the tokio runtime.
pub fn spawn_streaming(program: &Path, args: &[OsString]) -> Result<StreamingChild, RunError> {
    let mut command = tokio::process::Command::from(super::tool_command(program));
    command
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut wrapped = CommandWrap::from(command);
    // Cancel must stop yt-dlp's own children too (ffmpeg, the PyInstaller payload on Windows).
    #[cfg(unix)]
    wrapped.wrap(ProcessGroup::leader());
    #[cfg(windows)]
    {
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        wrapped.wrap(CreationFlags(CREATE_NO_WINDOW));
        wrapped.wrap(JobObject);
    }
    wrapped.wrap(KillOnDrop);
    let mut child = wrapped.spawn().map_err(|source| RunError::Spawn {
        program: program.to_path_buf(),
        source,
    })?;
    let (tx, lines) = mpsc::unbounded_channel();
    if let Some(stdout) = child.stdout().take() {
        tokio::spawn(forward(stdout, tx.clone(), StreamLine::Stdout));
    }
    if let Some(stderr) = child.stderr().take() {
        tokio::spawn(forward(stderr, tx, StreamLine::Stderr));
    }
    Ok(StreamingChild { child, lines })
}

/// Sends every line of `pipe` until EOF or a read error. Invalid UTF-8 is replaced, not dropped.
async fn forward<R>(pipe: R, tx: mpsc::UnboundedSender<StreamLine>, wrap: fn(String) -> StreamLine)
where
    R: AsyncRead + Unpin,
{
    let mut reader = BufReader::new(pipe);
    let mut buf = Vec::new();
    loop {
        buf.clear();
        match reader.read_until(b'\n', &mut buf).await {
            Ok(0) => return,
            Ok(_) => {
                let text = String::from_utf8_lossy(&buf);
                let line = text.trim_end_matches(['\n', '\r']).to_string();
                if tx.send(wrap(line)).is_err() {
                    return; // receiver gone: nobody wants more lines
                }
            }
            Err(err) => {
                // A closed receiver here means nobody is listening; the error has nowhere to go.
                let _ = tx.send(StreamLine::ReadFailed(err));
                return;
            }
        }
    }
}

impl StreamingChild {
    /// The next output line; `None` once both pipes are closed.
    pub async fn next_line(&mut self) -> Option<StreamLine> {
        self.lines.recv().await
    }

    /// Asks the OS to kill the process and every process it started. Does not wait.
    pub fn kill(&mut self) -> std::io::Result<()> {
        self.child.start_kill()
    }

    /// Waits for the process to exit.
    pub async fn wait(&mut self) -> std::io::Result<ExitStatus> {
        self.child.wait().await
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use crate::runtime::block_on;
    use std::time::Duration;

    fn sh_args(script: &str) -> Vec<OsString> {
        vec!["-c".into(), script.into()]
    }

    #[test]
    fn streams_stdout_and_stderr_lines() {
        let mut child = block_on(async {
            spawn_streaming(
                Path::new("/bin/sh"),
                &sh_args("echo out1; echo err1 >&2; echo out2"),
            )
            .unwrap()
        });
        let mut stdout_lines = Vec::new();
        let mut stderr_lines = Vec::new();
        block_on(async {
            while let Some(line) = child.next_line().await {
                match line {
                    StreamLine::Stdout(line) => stdout_lines.push(line),
                    StreamLine::Stderr(line) => stderr_lines.push(line),
                    StreamLine::ReadFailed(err) => panic!("read failed: {err}"),
                }
            }
        });
        assert_eq!(stdout_lines, ["out1", "out2"]);
        assert_eq!(stderr_lines, ["err1"]);
        let status = block_on(child.wait()).unwrap();
        assert!(status.success());
    }

    #[test]
    fn kill_stops_a_running_process() {
        let mut child = block_on(async {
            spawn_streaming(Path::new("/bin/sh"), &sh_args("echo started; sleep 30")).unwrap()
        });
        match block_on(child.next_line()).unwrap() {
            StreamLine::Stdout(line) => assert_eq!(line, "started"),
            other => panic!("unexpected first line: {other:?}"),
        }
        child.kill().unwrap();
        let status = block_on(async {
            tokio::time::timeout(Duration::from_secs(5), child.wait())
                .await
                .unwrap()
        })
        .unwrap();
        assert!(!status.success());
        let last = block_on(async {
            tokio::time::timeout(Duration::from_secs(5), child.next_line())
                .await
                .unwrap()
        });
        assert!(last.is_none());
    }

    #[test]
    fn kill_stops_child_processes_too() {
        let mut child = block_on(async {
            spawn_streaming(Path::new("/bin/sh"), &sh_args("sleep 30 & echo $!; wait")).unwrap()
        });
        let grandchild = match block_on(child.next_line()).unwrap() {
            StreamLine::Stdout(line) => line,
            other => panic!("unexpected first line: {other:?}"),
        };
        child.kill().unwrap();
        let status = block_on(async {
            tokio::time::timeout(Duration::from_secs(5), child.wait())
                .await
                .unwrap()
        })
        .unwrap();
        assert!(!status.success());
        let probe = std::process::Command::new("kill")
            .args(["-0", &grandchild])
            .status()
            .unwrap();
        assert!(!probe.success());
    }

    #[test]
    fn missing_program_is_spawn_error() {
        let err =
            block_on(async { spawn_streaming(Path::new("/nonexistent/yt-dlp"), &[]).unwrap_err() });
        match err {
            RunError::Spawn { program, .. } => {
                assert_eq!(program.as_path(), Path::new("/nonexistent/yt-dlp"))
            }
            other => panic!("unexpected error: {other:?}"),
        }
    }
}
