use std::fs;
use std::io;
use std::path::Path;
use std::time::Duration;

use anyhow::{Context, Result};

pub(crate) enum Mode {
    Version,
    Metadata,
    Download,
}

impl Mode {
    pub(crate) fn from_args(args: &[String]) -> Self {
        if args
            .iter()
            .any(|arg| arg == "--version" || arg == "-version")
        {
            Self::Version
        } else if args
            .iter()
            .any(|arg| arg == "-J" || arg == "--dump-single-json")
        {
            Self::Metadata
        } else {
            Self::Download
        }
    }

    pub(crate) fn dir_name(self) -> &'static str {
        match self {
            Self::Version => "version",
            Self::Metadata => "metadata",
            Self::Download => "download",
        }
    }
}

pub(crate) struct Fixture {
    pub(crate) stdout: String,
    pub(crate) stderr: String,
    pub(crate) exit_code: i32,
    pub(crate) line_delay: Option<Duration>,
}

impl Fixture {
    pub(crate) fn load(scenario: &Path, mode: Mode) -> Result<Self> {
        let dir = scenario.join(mode.dir_name());
        let stdout_path = dir.join("stdout.txt");
        let stderr_path = dir.join("stderr.txt");
        let exit_code_path = dir.join("exit_code");
        let delay_path = dir.join("line_delay_ms");

        let stdout = read_required(&stdout_path)?;
        let stderr = read_required(&stderr_path)?;
        let exit_code_raw = read_required(&exit_code_path)?;
        let exit_code: i32 = exit_code_raw
            .trim()
            .parse()
            .with_context(|| format!("reading {}", exit_code_path.display()))?;

        let line_delay = match read_optional(&delay_path)? {
            Some(raw) => Some(Duration::from_millis(
                raw.trim()
                    .parse::<u64>()
                    .with_context(|| format!("reading {}", delay_path.display()))?,
            )),
            None => None,
        };

        Ok(Self {
            stdout,
            stderr,
            exit_code,
            line_delay,
        })
    }
}

fn read_required(path: &Path) -> Result<String> {
    fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))
}

fn read_optional(path: &Path) -> Result<Option<String>> {
    match fs::read_to_string(path) {
        Ok(contents) => Ok(Some(contents)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => {
            Err(anyhow::Error::from(error)).with_context(|| format!("reading {}", path.display()))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn both_version_spellings_select_version() {
        assert!(matches!(
            Mode::from_args(&args(&["--version"])),
            Mode::Version
        ));
        assert!(matches!(
            Mode::from_args(&args(&["-version"])),
            Mode::Version
        ));
    }

    #[test]
    fn json_flag_selects_metadata() {
        assert!(matches!(
            Mode::from_args(&args(&["-J", "x"])),
            Mode::Metadata
        ));
    }
}
