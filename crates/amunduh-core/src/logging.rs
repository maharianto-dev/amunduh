//! File logging with daily rotation (spec §9).
use std::path::Path;

use tracing::level_filters::LevelFilter;
use tracing_appender::non_blocking::WorkerGuard;
use tracing_appender::rolling::{Builder, Rotation};
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::{Registry, reload};

use crate::settings::LogLevel;

/// How many daily log files to keep; older ones are deleted.
pub const MAX_LOG_FILES: usize = 14;

/// Keeps the background log writer alive; logs are flushed when it is dropped.
#[derive(Debug)]
#[must_use = "dropping the guard stops file logging"]
pub struct LogGuard {
    _worker: WorkerGuard,
    level: LogLevelHandle,
}

impl LogGuard {
    /// A handle that changes the level of this logger.
    pub fn level_handle(&self) -> LogLevelHandle {
        self.level.clone()
    }
}

/// Changes the log level of the running logger.
#[derive(Debug, Clone)]
pub struct LogLevelHandle {
    inner: reload::Handle<LevelFilter, Registry>,
}

impl LogLevelHandle {
    /// Switch logging to `level` immediately.
    pub fn set(&self, level: LogLevel) -> Result<(), LoggingError> {
        self.inner
            .reload(level_filter(level))
            .map_err(LoggingError::Reload)
    }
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
    /// The level could not be changed (the logger is gone).
    #[error("could not change the log level: {0}")]
    Reload(#[from] reload::Error),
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
    let (filter, handle) = reload::Layer::new(level_filter(level));
    tracing_subscriber::registry()
        .with(filter)
        .with(
            tracing_subscriber::fmt::layer()
                .with_writer(writer)
                .with_ansi(false),
        )
        .try_init()
        .map_err(|e| LoggingError::AlreadyInitialised(Box::new(e)))?;
    Ok(LogGuard {
        _worker: worker,
        level: LogLevelHandle { inner: handle },
    })
}

fn level_filter(level: LogLevel) -> LevelFilter {
    match level {
        LogLevel::Info => LevelFilter::INFO,
        LogLevel::Debug => LevelFilter::DEBUG,
    }
}
