//! Spawning external Tools.

mod run;

pub use run::{RunError, RunOutput, run_with_timeout};

use std::path::Path;
use std::process::{Command, Stdio};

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
