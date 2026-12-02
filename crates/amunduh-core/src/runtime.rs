//! Shared tokio runtime for running yt-dlp (spec §11).
//!
//! Freya's UI runs on its own executor, so the app cannot rely on an ambient
//! tokio runtime. This module owns a single multi-thread runtime that starts
//! lazily on first use, so the app and tests need no setup.

use std::future::Future;
use std::sync::OnceLock;
use tokio::runtime::{Builder, Runtime};
use tokio::task::JoinHandle;

static RUNTIME: OnceLock<Runtime> = OnceLock::new();

fn runtime() -> &'static Runtime {
    RUNTIME.get_or_init(|| {
        Builder::new_multi_thread()
            .worker_threads(2)
            .thread_name("amunduh-tokio")
            .enable_all()
            .build()
            // Without a runtime the app can't run any Tool; there is nothing to fall back to.
            .expect("starting the tokio runtime")
    })
}

/// Runs `future` on the shared runtime; await the handle from any executor (e.g. Freya's).
pub fn spawn<F>(future: F) -> JoinHandle<F::Output>
where
    F: Future + Send + 'static,
    F::Output: Send + 'static,
{
    runtime().spawn(future)
}

/// Blocks the current thread until `future` finishes on the shared runtime.
/// Must not be called from inside a tokio task.
pub fn block_on<F: Future>(future: F) -> F::Output {
    runtime().block_on(future)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn block_on_runs_on_the_shared_runtime() {
        assert_eq!(block_on(async { 1 + 1 }), 2);
    }

    #[test]
    fn spawn_then_block_on_yields_the_output() {
        assert_eq!(block_on(spawn(async { "done" })).unwrap(), "done");
    }

    #[test]
    fn foreign_threads_can_use_the_runtime() {
        let result = std::thread::spawn(|| block_on(spawn(async { 7 })).unwrap())
            .join()
            .unwrap();
        assert_eq!(result, 7);
    }
}
