//! Spawning external Tools.

mod run;
mod stream;

pub use run::{RunError, RunOutput, run_with_timeout};
pub use stream::{StreamLine, StreamingChild, spawn_streaming};

use std::path::Path;
use std::process::{Command, ExitStatus, Stdio};

/// The user-facing message for a failed Tool run: its `ERROR:` lines,
/// else all of stderr, else the exit status.
pub(crate) fn failure_message(tool: &str, stderr: &str, status: ExitStatus) -> String {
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
        format!("{tool} exited with {status}")
    } else {
        trimmed.to_owned()
    }
}

/// A `Command` for `program` with stdin closed that opens no console window on Windows.
pub fn tool_command(program: &Path) -> Command {
    let mut cmd = Command::new(program);
    cmd.stdin(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;

        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}
