mod replay;
mod scenario;

use std::env;
use std::path::{Path, PathBuf};

use anyhow::{Result, bail};
use scenario::{Fixture, Mode};

fn run() -> Result<i32> {
    let args: Vec<String> = env::args().skip(1).collect();
    let scenario = match env::var("FAKE_YTDLP_SCENARIO") {
        Ok(value) => PathBuf::from(value),
        Err(_) => bail!("FAKE_YTDLP_SCENARIO is not set"),
    };

    if let Some(log_path) = env::var_os("FAKE_YTDLP_ARGS_LOG") {
        replay::log_args(Path::new(&log_path), &args)?;
    }

    let mode = Mode::from_args(&args);
    let fixture = Fixture::load(&scenario, mode)?;
    replay::replay(&fixture)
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
