//! File logging with daily rotation (spec §9).
use std::path::Path;

use tracing::level_filters::LevelFilter;
use tracing_appender::non_blocking::WorkerGuard;
use tracing_appender::rolling::{Builder, Rotation};

use crate::settings::LogLevel;

/// How many daily log files to keep; older ones are deleted.
pub const MAX_LOG_FILES: usize = 14;

/// Keeps the background log writer alive; logs are flushed when it is dropped.
#[derive(Debug)]
#[must_use = "dropping the guard stops file logging"]
pub struct LogGuard {
    _worker: WorkerGuard,
}

/// Failure to start file logging.
#[derive(Debug, thiserror::Error)]
pub enum LoggingError {
    /// The rolling log file could not be created.
    #[error("could not create the log file: {0}")]
    Appender(#[from] tracing_appender::rolling::InitError),
    /// A global subscriber was already installed.
    #[error("could not install the log subscriber: {0}")]
    AlreadyInitialised(Box<dyn std::error::Error + Send + Sync + 'static>),
}

/// Start logging to `logs_dir/amunduh.YYYY-MM-DD.log` at `level`.
pub fn init_logging(logs_dir: &Path, level: LogLevel) -> Result<LogGuard, LoggingError> {
    let appender = Builder::new()
        .rotation(Rotation::DAILY)
        .filename_prefix("amunduh")
        .filename_suffix("log")
        .max_log_files(MAX_LOG_FILES)
        .build(logs_dir)?;
    let (writer, worker) = tracing_appender::non_blocking(appender);
    tracing_subscriber::fmt()
        .with_writer(writer)
        .with_ansi(false)
        .with_max_level(level_filter(level))
        .try_init()
        .map_err(LoggingError::AlreadyInitialised)?;
    Ok(LogGuard { _worker: worker })
}

fn level_filter(level: LogLevel) -> LevelFilter {
    match level {
        LogLevel::Info => LevelFilter::INFO,
        LogLevel::Debug => LevelFilter::DEBUG,
    }
}
