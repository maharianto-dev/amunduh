use std::fs::OpenOptions;
use std::io::{self, Write};
use std::path::Path;
use std::thread;

use anyhow::{Context, Result};

use crate::scenario::Fixture;

pub(crate) fn replay(fixture: &Fixture) -> Result<i32> {
    let mut stdout = io::stdout().lock();
    let lines: Vec<&str> = fixture.stdout.split_inclusive('\n').collect();
    for (index, line) in lines.iter().enumerate() {
        stdout.write_all(line.as_bytes())?;
        stdout.flush()?;
        if index + 1 == lines.len() {
            continue;
        }
        if let Some(delay) = fixture.line_delay {
            thread::sleep(delay);
        }
    }

    let mut stderr = io::stderr().lock();
    stderr.write_all(fixture.stderr.as_bytes())?;
    stderr.flush()?;
    Ok(fixture.exit_code)
}

pub(crate) fn log_args(path: &Path, args: &[String]) -> Result<()> {
    let line = serde_json::to_string(args)?;
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .with_context(|| format!("opening {}", path.display()))?;
    writeln!(file, "{line}")?;
    Ok(())
}
