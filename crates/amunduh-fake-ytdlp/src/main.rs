mod replay;
mod scenario;

use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use scenario::{Fixture, Mode};

fn run() -> Result<i32> {
    let args: Vec<String> = env::args().skip(1).collect();
    let scenario = scenario_dir()?;

    if let Some(log_path) = env::var_os("FAKE_YTDLP_ARGS_LOG") {
        replay::log_args(Path::new(&log_path), &args)?;
    }

    let mode = Mode::from_args(&args);
    let fixture = Fixture::load(&scenario, mode)?;
    replay::replay(&fixture)
}

// The real app spawns tools without any of our env vars, so the binary must
// also find its scenario when `FAKE_YTDLP_SCENARIO` is unset. In that case it
// looks for a sidecar file next to the executable: `<exe file name>.scenario`
// (e.g. `/tmp/x/yt-dlp.scenario`, or `yt-dlp.exe.scenario` on Windows). The
// tests copy the binary under another name (`yt-dlp`, `ffmpeg`) beside such a
// sidecar, so this is what makes those copies work.
fn scenario_dir() -> Result<PathBuf> {
    if let Some(scenario) = env::var_os("FAKE_YTDLP_SCENARIO") {
        return Ok(PathBuf::from(scenario));
    }

    let exe = env::current_exe().context("failed to resolve current executable path")?;
    // Append ".scenario" to the full file name (incl. any extension) rather than
    // using with_extension, which would replace the existing extension.
    let dir = exe
        .parent()
        .context("current executable path has no parent directory")?;
    let mut sidecar_name = match exe.file_name() {
        Some(name) => name.to_os_string(),
        None => bail!("current executable path has no file name"),
    };
    sidecar_name.push(".scenario");
    let sidecar_path = dir.join(sidecar_name);

    match fs::read_to_string(&sidecar_path) {
        Ok(contents) => Ok(PathBuf::from(contents.trim())),
        Err(error) if error.kind() == io::ErrorKind::NotFound => bail!(
            "FAKE_YTDLP_SCENARIO is not set and no sidecar {} exists",
            sidecar_path.display()
        ),
        Err(error) => Err(error)
            .with_context(|| format!("failed to read scenario sidecar {}", sidecar_path.display())),
    }
}

fn main() {
    match run() {
        Ok(code) => std::process::exit(code),
        Err(e) => {
            eprintln!("fake-yt-dlp: {e:#}");
            std::process::exit(2);
        }
    }
}
