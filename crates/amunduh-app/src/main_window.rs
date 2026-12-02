use amunduh_core::logging::LogGuard;
use amunduh_core::store::Store;
use amunduh_core::window::{MIN_WINDOW_SIZE, WindowSize};
use freya::prelude::*;

use crate::app_context::AppContext;
use crate::app_with;
use crate::startup::Startup;

/// Build the main window from startup; also returns the log guard to keep alive.
pub fn main_window(startup: Startup) -> (WindowConfig, Option<LogGuard>) {
    let ctx = AppContext::new(startup.problems, startup.window_size);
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
