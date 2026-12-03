use std::ffi::OsString;
use std::rc::Rc;

use amunduh_core::logging::LogGuard;
use amunduh_core::store::Store;
use amunduh_core::window::{MIN_WINDOW_SIZE, WindowSize};
use freya::prelude::*;

use crate::app_context::AppContext;
use crate::app_with;
use crate::os_theme::watch_os_theme;
use crate::startup::Startup;
use crate::{PickFolder, PickTool, SetLogLevel, SettingsEnv, ToolEnv};

/// App id; must match the `.desktop` file name in `packaging/linux/`.
const APP_ID: &str = "dev.maharianto.Amunduh";
/// Window icon, 256x256 PNG exported from the source artwork.
const WINDOW_ICON: &[u8] = include_bytes!("../assets/logo-256.png");

/// Build the main window from startup; also returns the log guard to keep alive.
pub fn main_window(startup: Startup) -> (WindowConfig, Option<LogGuard>) {
    let mut problems = startup.problems;
    let search_path = match std::env::var_os("PATH") {
        Some(path) => path,
        None => {
            tracing::warn!("PATH is not set; Auto-Detect will find no Tools");
            problems.push(
                "PATH isn't set, so Amunduh can't find yt-dlp or ffmpeg automatically. Choose them in Settings."
                    .to_string(),
            );
            OsString::new()
        }
    };
    let pick: PickTool = Rc::new(|tool| {
        rfd::FileDialog::new()
            .set_title(format!("Choose {tool}"))
            .pick_file()
    });
    let tools = ToolEnv::new(startup.store.clone(), search_path, pick);

    let (os_prefers_dark, theme_problem) = watch_os_theme();
    if let Some(problem) = theme_problem {
        tracing::warn!(%problem, "could not watch the OS theme");
        problems.push(problem);
    }
    let pick_folder: PickFolder = Rc::new(|| {
        rfd::FileDialog::new()
            .set_title("Choose Download Directory")
            .pick_folder()
    });
    let set_log_level: SetLogLevel = match startup.log_guard.as_ref() {
        Some(guard) => {
            let handle = guard.level_handle();
            Rc::new(move |level| {
                handle
                    .set(level)
                    .map_err(|e| format!("Couldn't change the log level ({e})."))
            })
        }
        None => Rc::new(|_| {
            Err(
                "Logging isn't running, so the log level can't be changed this session."
                    .to_string(),
            )
        }),
    };
    let settings = SettingsEnv::new(
        startup.settings,
        startup.store.clone(),
        pick_folder,
        set_log_level,
        os_prefers_dark,
    );

    let ctx = AppContext::new(problems, startup.window_size, tools, settings);
    let tracked = ctx.window_size();
    let quit_guard = ctx.quit_guard();
    let store = startup.store;

    let window = WindowConfig::new(move || app_with(ctx.clone()))
        .with_title("Amunduh")
        .with_icon(LaunchConfig::window_icon(WINDOW_ICON))
        .with_app_id(APP_ID)
        .with_size(startup.window_size.width, startup.window_size.height)
        .with_min_size(MIN_WINDOW_SIZE.width, MIN_WINDOW_SIZE.height)
        .with_on_close(move |_, _| {
            let decision = quit_guard.on_close_requested();
            if matches!(decision, CloseDecision::Close) {
                save_window_size(store.as_deref(), tracked.get());
            }
            decision
        });

    (window, startup.log_guard)
}

fn save_window_size(store: Option<&Store>, size: WindowSize) {
    let Some(store) = store else { return };
    match store.save_window_size(size) {
        Ok(()) => tracing::debug!(?size, "saved window size"),
        Err(e) => tracing::error!(error = %e, "could not save the window size"),
    }
}
