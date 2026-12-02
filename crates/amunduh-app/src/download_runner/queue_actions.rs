//! The Queue tab's actions (spec §7): add, run the chosen ones, stop, retry, remove.

use amunduh_core::download::{
    Download, DownloadId, DownloadState, NewDownload, is_duplicate, log_state_change, now_ms,
};
use amunduh_core::store::{Store, StoreError};

use super::{DownloadRunner, NO_DATABASE};

/// Shown when the same Video with the same Format Choice is already in the Queue.
pub(crate) const DUPLICATE: &str = "This video with the same format is already in the Queue.";
/// Shown when Remove is pressed but the database couldn't be opened at startup.
const NO_DATABASE_REMOVE: &str =
    "The download can't be removed because the database isn't open. See the log for details.";

impl DownloadRunner {
    /// The Downloads in the Queue, oldest first (subscribes the caller).
    pub(crate) fn queue_list(&self) -> Vec<Download> {
        self.listed.read().clone()
    }

    /// Whether the Download `id` is waiting its turn to run (subscribes the caller).
    pub(crate) fn is_waiting(&self, id: DownloadId) -> bool {
        self.queue.read().is_waiting(id)
    }

    /// Whether any Download is waiting its turn (subscribes the caller).
    pub(crate) fn has_waiting(&self) -> bool {
        self.queue.read().has_waiting()
    }

    /// Saves `new` as Queued without starting it.
    pub(crate) fn add_to_queue(&self, new: NewDownload) {
        self.create(&new);
    }

    /// Runs the chosen Queued Downloads one after another, oldest first.
    pub(crate) fn download_selected(&self, ids: &[DownloadId]) {
        let chosen: Vec<Download> = self
            .listed
            .peek()
            .iter()
            .filter(|d| d.state == DownloadState::Queued && ids.contains(&d.id))
            .cloned()
            .collect();
        self.run_all(chosen);
    }

    /// Runs every Queued Download one after another, oldest first.
    pub(crate) fn download_all(&self) {
        let chosen: Vec<Download> = self
            .listed
            .peek()
            .iter()
            .filter(|d| d.state == DownloadState::Queued)
            .cloned()
            .collect();
        self.run_all(chosen);
    }

    /// Stop queue: the running Download finishes; nothing else starts.
    pub(crate) fn stop_queue(&self) {
        tracing::info!("queue stopped");
        let mut queue = self.queue;
        queue.write().clear_waiting();
    }

    /// Puts a Failed or Cancelled Download back to Queued and runs it.
    pub(crate) fn retry(&self, id: DownloadId) {
        let Some(mut download) = self.listed.peek().iter().find(|d| d.id == id).cloned() else {
            tracing::error!(
                download = id.0,
                "retry pressed for a download not in the Queue"
            );
            return;
        };
        let from = download.state;
        if !matches!(from, DownloadState::Failed | DownloadState::Cancelled) {
            tracing::error!(
                download = id.0,
                state = from.as_str(),
                "retry pressed for a download that can't be retried"
            );
            return;
        }
        download.state = DownloadState::Queued;
        download.error_message = None;
        download.updated_at_ms = now_ms();
        log_state_change(id, from, DownloadState::Queued, "retry");
        self.save(&download);
        self.enqueue(download);
    }

    /// Takes a Download that isn't running out of the Queue and the database.
    pub(crate) fn remove(&self, id: DownloadId) {
        if self.queue.peek().running() == Some(id) {
            tracing::error!(download = id.0, "remove pressed for the running download");
            return;
        }
        let Some(store) = self.store.peek().clone() else {
            tracing::error!(
                download = id.0,
                "remove pressed but the database isn't open"
            );
            self.toasts.push_error(NO_DATABASE_REMOVE);
            return;
        };
        let mut queue = self.queue;
        queue.write().remove(id);
        match store.delete_download(id) {
            Ok(()) => tracing::info!(download = id.0, "download removed from the Queue"),
            Err(e) => {
                tracing::error!(download = id.0, error = %e, "could not remove the download");
                self.toasts
                    .push_error(format!("Couldn't remove the download ({e})."));
            }
        }
        self.refresh();
    }

    /// Saves `new` as Queued, unless the same Video and Format Choice is already
    /// in the Queue (then a warning shows and nothing is saved).
    pub(super) fn create(&self, new: &NewDownload) -> Option<Download> {
        if is_duplicate(self.listed.peek().as_slice(), new) {
            tracing::info!(video = %new.video_id, "duplicate download not added");
            self.toasts.push_info(DUPLICATE);
            return None;
        }
        let Some(store) = self.store.peek().clone() else {
            tracing::error!("a download was added but the database isn't open");
            self.toasts.push_error(NO_DATABASE);
            return None;
        };
        match store.add_download(new, now_ms()) {
            Ok(download) => {
                tracing::info!(download = download.id.0, title = %download.title, state = "queued", "download created");
                self.refresh();
                Some(download)
            }
            Err(e) => {
                tracing::error!(error = %e, "could not save the new download");
                self.toasts
                    .push_error(format!("Couldn't save the download ({e})."));
                None
            }
        }
    }

    /// Reloads the Queue from the database.
    pub(super) fn refresh(&self) {
        let Some(store) = self.store.peek().clone() else {
            tracing::error!("no database to load the Queue from");
            return;
        };
        match load_queue(&store) {
            Ok(list) => {
                let mut listed = self.listed;
                *listed.write() = list;
            }
            Err(e) => {
                tracing::error!(error = %e, "could not load the Queue");
                self.toasts
                    .push_error(format!("Couldn't load the Queue ({e})."));
            }
        }
    }

    fn run_all(&self, chosen: Vec<Download>) {
        tracing::info!(count = chosen.len(), "running chosen downloads");
        let mut queue = self.queue;
        for download in chosen {
            queue.write().push(download);
        }
        self.start_next();
    }
}

/// The Downloads in the Queue, oldest first.
fn load_queue(store: &Store) -> Result<Vec<Download>, StoreError> {
    Ok(store
        .list_downloads()?
        .into_iter()
        .filter(|d| d.state.in_queue())
        .collect())
}
