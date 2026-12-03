//! App-wide Download runner: starts Queued Downloads one at a time (spec §6)
//! and keeps the running one's Stage and progress for the UI.

use std::rc::Rc;

use amunduh_core::download::{Download, DownloadState, NewDownload, log_state_change, now_ms};
use amunduh_core::download_run::cancel::{CancelReason, CancelToken};
use amunduh_core::download_run::finish::{mark_finished, mark_started};
use amunduh_core::download_run::queue::RunQueue;
use amunduh_core::download_run::runner::{RunEvent, RunOutcome, run_download};
use amunduh_core::runtime;
use amunduh_core::store::Store;
use freya::prelude::*;
use tokio::sync::mpsc;

use crate::active_run::{ActiveRun, attach_speed_summary};
use crate::done_list::DoneList;
use crate::quit_guard::QuitGuard;
use crate::toasts::Toasts;
use crate::tools_state::ToolsState;

mod queue_actions;

/// Shown when Download now is pressed but the database couldn't be opened at startup.
pub(crate) const NO_DATABASE: &str =
    "Downloads can't start because the database isn't open. See the log for details.";
/// A queued Download failed to start because yt-dlp is no longer set up.
pub(crate) const YTDLP_NOT_READY: &str = "yt-dlp isn't set up. Choose it in Settings.";

/// App-wide runner handle; cheap to copy.
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct DownloadRunner {
    queue: State<RunQueue>,
    /// The Downloads in the Queue, oldest first.
    queue_rows: State<Vec<Download>>,
    active: State<Option<ActiveRun>>,
    last_finished: State<Option<Download>>,
    cancel: State<Option<CancelToken>>,
    quitting: State<bool>,
    quit_prompt: State<bool>,
    tools: ToolsState,
    store: State<Option<Rc<Store>>>,
    quit_guard: State<QuitGuard>,
    toasts: Toasts,
    /// Reloaded with the Queue, since a Download that finishes moves from the Queue to the Done List.
    done: DoneList,
}

impl DownloadRunner {
    /// The running Download, if any (subscribes the caller).
    pub(crate) fn active(&self) -> Option<ActiveRun> {
        self.active.read().clone()
    }

    /// The Download that ended last, if any (subscribes the caller).
    pub(crate) fn last_finished(&self) -> Option<Download> {
        self.last_finished.read().clone()
    }

    /// Whether the "quit and cancel?" confirmation is showing (subscribes the caller).
    pub(crate) fn quit_prompt_open(&self) -> bool {
        *self.quit_prompt.read()
    }

    /// Saves `new` as Queued, then starts it, or lets it wait its turn.
    pub(crate) fn download_now(&self, new: NewDownload) {
        if let Some(download) = self.create(&new) {
            self.enqueue(download);
        }
    }

    /// Puts `download` in line to run and starts it if nothing is running.
    fn enqueue(&self, download: Download) {
        let id = download.id;
        let mut queue = self.queue;
        if !queue.write().push(download) {
            tracing::info!(
                download = id.0,
                "already waiting or running; not added again"
            );
        }
        self.start_next();
    }

    /// Stops the running Download; it becomes Cancelled.
    pub(crate) fn cancel(&self) {
        self.cancel_for(CancelReason::User);
    }

    /// The user confirmed quitting: stop yt-dlp, put the Download back in the Queue, close.
    pub(crate) fn confirm_quit(&self) {
        let mut prompt = self.quit_prompt;
        *prompt.write() = false;
        let mut quitting = self.quitting;
        *quitting.write() = true;
        if self.active.peek().is_none() {
            close_window();
            return;
        }
        self.cancel_for(CancelReason::Quit);
    }

    /// The user chose to keep the app open.
    pub(crate) fn dismiss_quit(&self) {
        let mut prompt = self.quit_prompt;
        *prompt.write() = false;
    }

    fn cancel_for(&self, reason: CancelReason) {
        if let Some(token) = self.cancel.peek().as_ref() {
            tracing::info!(?reason, "cancel requested");
            token.cancel(reason);
        }
    }

    fn start_next(&self) {
        if *self.quitting.peek() {
            return;
        }
        let mut queue = self.queue;
        let Some(mut download) = queue.write().start_next() else {
            return;
        };
        let Some(tools) = self.tools.run_tools() else {
            // Every waiting Download would fail the same way, so the batch stops here.
            queue.write().clear_waiting();
            tracing::error!("yt-dlp isn't set up; the queue is stopped");
            self.finish(
                download,
                RunOutcome::Failed {
                    message: YTDLP_NOT_READY.to_string(),
                },
            );
            return;
        };
        mark_started(&mut download, now_ms());
        log_state_change(
            download.id,
            DownloadState::Queued,
            DownloadState::Downloading,
            "started",
        );
        self.save(&download);
        let token = CancelToken::new();
        let mut cancel = self.cancel;
        *cancel.write() = Some(token.clone());
        let mut active = self.active;
        *active.write() = Some(ActiveRun::new(download.clone(), now_ms()));
        self.quit_guard.peek().set_running(true);

        let runner = *self;
        let (tx, mut rx) = mpsc::unbounded_channel();
        let to_run = download.clone();
        spawn_in_window(async move {
            // yt-dlp runs on the shared tokio runtime; the window task only receives events.
            let handle =
                runtime::spawn(async move { run_download(&tools, &to_run, &tx, &token).await });
            while let Some(event) = rx.recv().await {
                runner.apply(event);
            }
            let outcome = match handle.await {
                Ok(outcome) => outcome,
                Err(e) => {
                    tracing::error!(error = %e, "the download task crashed");
                    RunOutcome::Failed {
                        message: format!("The download crashed ({e})."),
                    }
                }
            };
            runner.finish(download, outcome);
        });
    }

    fn apply(&self, event: RunEvent) {
        let mut active = self.active;
        let mut guard = active.write();
        let Some(run) = guard.as_mut() else {
            tracing::error!("run event arrived with no active download");
            return;
        };
        run.apply(event, now_ms());
    }

    fn finish(&self, mut download: Download, outcome: RunOutcome) {
        let from = download.state;
        let finished_at = now_ms();
        mark_finished(&mut download, outcome, finished_at);
        if let Some(run) = self.active.peek().as_ref() {
            attach_speed_summary(&mut download, run, finished_at);
        }
        log_state_change(download.id, from, download.state, "run ended");
        if let Some(message) = &download.error_message {
            tracing::error!(download = download.id.0, %message, "download failed");
        }
        self.save(&download);
        let mut cancel = self.cancel;
        *cancel.write() = None;
        let mut active = self.active;
        *active.write() = None;
        let mut last = self.last_finished;
        *last.write() = Some(download);
        let mut queue = self.queue;
        queue.write().finish();
        self.quit_guard.peek().set_running(false);
        if *self.quitting.peek() {
            close_window();
            return;
        }
        self.start_next();
    }

    /// Saves `download`; on failure logs it, shows a toast and returns false.
    fn save(&self, download: &Download) -> bool {
        let Some(store) = self.store.peek().clone() else {
            tracing::error!(
                download = download.id.0,
                "no database to save the download in"
            );
            return false;
        };
        let saved = match store.update_download(download) {
            Ok(()) => true,
            Err(e) => {
                tracing::error!(download = download.id.0, error = %e, "could not save the download");
                self.toasts
                    .push_error(format!("Couldn't save the download ({e})."));
                false
            }
        };
        self.refresh();
        saved
    }
}

fn close_window() {
    tracing::info!("closing the window after the quit confirmation");
    Platform::get().close_window(Platform::window_id());
}

/// Creates the app-wide runner, provides it as context, and registers the quit prompt.
pub(crate) fn use_init_download_runner(
    store: Option<Rc<Store>>,
    quit_guard: QuitGuard,
    toasts: Toasts,
    tools: ToolsState,
    done: DoneList,
) -> DownloadRunner {
    let quit_prompt = use_state(|| false);
    let ask_guard = quit_guard.clone();
    use_hook(move || {
        ask_guard.set_ask(move || {
            let mut prompt = quit_prompt;
            *prompt.write() = true;
        });
    });
    let queue = use_state(RunQueue::new);
    let queue_rows = use_state(Vec::new);
    let active = use_state(|| None);
    let last_finished = use_state(|| None);
    let cancel = use_state(|| None);
    let quitting = use_state(|| false);
    let store = use_state(|| store);
    let quit_guard = use_state(|| quit_guard);
    let runner = use_provide_context(|| DownloadRunner {
        queue,
        queue_rows,
        active,
        last_finished,
        cancel,
        quitting,
        quit_prompt,
        tools,
        store,
        quit_guard,
        toasts,
        done,
    });
    // Loaded after the first render, so a load error can show as a toast.
    use_hook(move || {
        if runner.store.peek().is_some() {
            spawn(async move { runner.refresh() });
        }
    });
    runner
}

/// Gets the runner provided by the root.
pub(crate) fn use_download_runner() -> DownloadRunner {
    use_consume::<DownloadRunner>()
}
