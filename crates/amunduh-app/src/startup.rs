//! Everything the app does before its window opens.

mod initial_settings;

use std::path::Path;
use std::rc::Rc;

use amunduh_core::download::{DownloadState, log_state_change, now_ms};
use amunduh_core::logging::{LogGuard, init_logging};
use amunduh_core::paths::AppDirs;
use amunduh_core::settings::{Settings, os_downloads_dir};
use amunduh_core::store::{Store, StoreError};
use amunduh_core::window::{WindowSize, initial_window_size};

/// Shown when the database can't be opened (exact text; tests match it).
pub const DB_OPEN_FAILED: &str = "Couldn't open the database. Settings and downloads won't be saved this session. See the log for details.";

/// What startup produced.
#[derive(Debug)]
pub struct Startup {
    /// The open Store, or None if it could not be opened.
    pub store: Option<Rc<Store>>,
    /// Settings to start with: saved ones, or the initial ones on a fresh database.
    pub settings: Settings,
    /// Window size to open with.
    pub window_size: WindowSize,
    /// User-facing messages to show as error toasts.
    pub problems: Vec<String>,
    /// Keeps file logging alive; hold it until the app exits.
    pub log_guard: Option<LogGuard>,
}

impl Startup {
    /// A startup that couldn't save anything, with one user-facing problem.
    fn unsaved(problem: String, home: Option<&Path>) -> Self {
        let (settings, extra) = initial_settings::initial_settings(os_downloads_dir(), home);
        let mut problems = vec![problem];
        if let Some(extra) = extra {
            problems.push(extra);
        }
        Self {
            store: None,
            settings,
            window_size: initial_window_size(None),
            problems,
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
            Startup::unsaved(problem, None)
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
        return Startup::unsaved(problem, Some(dirs.home()));
    }

    let store = Store::open(&dirs.db_path());
    let resolved = resolve_settings(store.as_ref(), dirs.home());
    let settings = resolved.settings;

    let log_guard = match init_logging(&dirs.logs_dir(), settings.log_level) {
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
    if let Some(e) = &resolved.load_error {
        tracing::error!(error = %e, "could not read settings");
        problems.push(format!(
            "Couldn't read your settings ({e}). Using the defaults."
        ));
    }
    if let Some(problem) = resolved.problem {
        problems.push(problem);
    }

    // Saving the initial settings once keeps a missing-Downloads warning from repeating every launch.
    if resolved.fresh
        && let Ok(store) = &store
        && let Err(e) = store.save_settings(&settings)
    {
        tracing::error!(error = %e, "could not save the initial settings");
        problems.push(format!("Couldn't save your settings ({e})."));
    }

    let (window_size, size_problem) = resolve_window_size(store.as_ref());
    if let Some(problem) = size_problem {
        problems.push(problem);
    }

    if let Ok(store) = &store {
        match store.reset_interrupted_downloads(now_ms()) {
            Ok(ids) => {
                for id in ids {
                    log_state_change(
                        id,
                        DownloadState::Downloading,
                        DownloadState::Queued,
                        "interrupted by the last exit",
                    );
                }
            }
            Err(e) => {
                tracing::error!(error = %e, "could not reset interrupted downloads");
                problems.push(format!("Couldn't restore interrupted downloads ({e})."));
            }
        }
    }

    tracing::info!(data_dir = %dirs.root().display(), "Amunduh started");

    Startup {
        store: store.ok().map(Rc::new),
        settings,
        window_size,
        problems,
        log_guard,
    }
}

/// The settings to start with, and what went wrong getting them.
struct ResolvedSettings {
    settings: Settings,
    /// User-facing problem from building the initial settings.
    problem: Option<String>,
    /// Saved settings exist but couldn't be read.
    load_error: Option<StoreError>,
    /// Nothing was saved yet: the initial settings should be saved now.
    fresh: bool,
}

/// Saved settings if readable; otherwise the initial ones.
fn resolve_settings(store: Result<&Store, &StoreError>, home: &Path) -> ResolvedSettings {
    let loaded = match store {
        Ok(store) => store.load_settings(),
        // The open failure is reported separately; nothing can be saved this session.
        Err(_) => Ok(None),
    };
    let (load_error, fresh) = match loaded {
        Ok(Some(settings)) => {
            return ResolvedSettings {
                settings,
                problem: None,
                load_error: None,
                fresh: false,
            };
        }
        Ok(None) => (None, store.is_ok()),
        Err(e) => (Some(e), false),
    };
    let (settings, problem) = initial_settings::initial_settings(os_downloads_dir(), Some(home));
    ResolvedSettings {
        settings,
        problem,
        load_error,
        fresh,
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
