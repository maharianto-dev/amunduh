//! Everything the app does before its window opens.

use std::rc::Rc;

use amunduh_core::logging::{LogGuard, init_logging};
use amunduh_core::paths::AppDirs;
use amunduh_core::settings::LogLevel;
use amunduh_core::store::{Store, StoreError};
use amunduh_core::window::{WindowSize, initial_window_size};

/// Shown when the database can't be opened (exact text; tests match it).
pub const DB_OPEN_FAILED: &str = "Couldn't open the database. Settings and downloads won't be saved this session. See the log for details.";

/// What startup produced.
#[derive(Debug)]
pub struct Startup {
    /// The open Store, or None if it could not be opened.
    pub store: Option<Rc<Store>>,
    /// Window size to open with.
    pub window_size: WindowSize,
    /// User-facing messages to show as error toasts.
    pub problems: Vec<String>,
    /// Keeps file logging alive; hold it until the app exits.
    pub log_guard: Option<LogGuard>,
}

impl Startup {
    /// A startup that couldn't save anything, with one user-facing problem.
    fn unsaved(problem: String) -> Self {
        Self {
            store: None,
            window_size: initial_window_size(None),
            problems: vec![problem],
            log_guard: None,
        }
    }
}

/// Start up using `<home>/.config/amunduh`.
pub fn start() -> Startup {
    match AppDirs::from_home_dir() {
        Ok(dirs) => start_in(&dirs),
        Err(e) => {
            let problem = format!(
                "Couldn't find your home folder ({e}). Nothing will be saved this session."
            );
            // File logging isn't running yet, so stderr is the only log available.
            eprintln!("amunduh: {problem}");
            Startup::unsaved(problem)
        }
    }
}

/// Start up with app data under `dirs`.
pub fn start_in(dirs: &AppDirs) -> Startup {
    let mut problems = Vec::new();

    if let Err(e) = dirs.ensure() {
        let problem = format!(
            "Couldn't create the app data folder at {} ({e}). Nothing will be saved this session.",
            dirs.root().display()
        );
        // File logging isn't running yet, so stderr is the only log available.
        eprintln!("amunduh: {problem}");
        return Startup::unsaved(problem);
    }

    let store = Store::open(&dirs.db_path());
    let (level, settings_error) = resolve_log_level(store.as_ref());

    let log_guard = match init_logging(&dirs.logs_dir(), level) {
        Ok(guard) => Some(guard),
        Err(e) => {
            problems.push(format!("Couldn't start logging ({e})."));
            None
        }
    };

    if let Err(e) = &store {
        tracing::error!(error = %e, path = %dirs.db_path().display(), "could not open the database");
        problems.push(DB_OPEN_FAILED.to_string());
    }
    if let Some(e) = &settings_error {
        tracing::error!(error = %e, "could not read settings");
        problems.push(format!(
            "Couldn't read your settings ({e}). Using the defaults."
        ));
    }

    let (window_size, size_problem) = resolve_window_size(store.as_ref());
    if let Some(problem) = size_problem {
        problems.push(problem);
    }

    tracing::info!(data_dir = %dirs.root().display(), "Amunduh started");

    Startup {
        store: store.ok().map(Rc::new),
        window_size,
        problems,
        log_guard,
    }
}

/// Pick the log level from saved settings, remembering any load error.
fn resolve_log_level(store: Result<&Store, &StoreError>) -> (LogLevel, Option<StoreError>) {
    match store {
        Ok(store) => match store.load_settings() {
            Ok(Some(settings)) => (settings.log_level, None),
            Ok(None) => (LogLevel::Info, None),
            Err(e) => (LogLevel::Info, Some(e)),
        },
        Err(_) => (LogLevel::Info, None),
    }
}

/// Pick the window size from saved settings; a load error is minor but still reported.
fn resolve_window_size(store: Result<&Store, &StoreError>) -> (WindowSize, Option<String>) {
    match store {
        Ok(store) => match store.load_window_size() {
            Ok(saved) => (initial_window_size(saved), None),
            Err(e) => {
                tracing::error!(error = %e, "could not read the saved window size");
                (
                    initial_window_size(None),
                    Some(format!(
                        "Couldn't restore the window size ({e}). Using the default size."
                    )),
                )
            }
        },
        Err(_) => (initial_window_size(None), None),
    }
}
