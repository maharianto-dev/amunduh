use std::ffi::OsString;
use std::rc::Rc;

use amunduh_core::logging::LogGuard;
use amunduh_core::store::Store;
use amunduh_core::window::{MIN_WINDOW_SIZE, WindowSize};
use freya::prelude::*;

use crate::app_context::AppContext;
use crate::app_with;
use crate::startup::Startup;
use crate::{PickTool, ToolEnv};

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

    let ctx = AppContext::new(problems, startup.window_size, tools);
    let tracked = ctx.window_size();
    let store = startup.store;

    let window = WindowConfig::new(move || app_with(ctx.clone()))
        .with_title("Amunduh")
        .with_size(startup.window_size.width, startup.window_size.height)
        .with_min_size(MIN_WINDOW_SIZE.width, MIN_WINDOW_SIZE.height)
        .with_on_close(move |_, _| {
            save_window_size(store.as_deref(), tracked.get());
            CloseDecision::Close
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
