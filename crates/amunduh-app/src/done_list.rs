//! The Done List (spec §7): Done Downloads, newest finished first.

mod open_actions;

use std::collections::HashSet;
use std::rc::Rc;

use amunduh_core::download::{Download, DownloadId, DownloadState};
use amunduh_core::store::{Store, StoreError};
use freya::prelude::*;

use crate::open_env::OpenPath;
use crate::toasts::Toasts;

/// Shown when Remove is pressed but the database couldn't be opened at startup.
const NO_DATABASE_REMOVE: &str =
    "The download can't be removed because the database isn't open. See the log for details.";

/// App-wide Done List handle; cheap to copy.
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct DoneList {
    rows: State<Vec<Download>>,
    /// Done Downloads whose file was gone when Play was pressed.
    missing: State<HashSet<DownloadId>>,
    store: State<Option<Rc<Store>>>,
    opener: State<OpenPath>,
    toasts: Toasts,
}

impl DoneList {
    /// The Done Downloads, newest finished first (subscribes the caller).
    pub(crate) fn rows(&self) -> Vec<Download> {
        self.rows.read().clone()
    }

    /// Whether the Done Download `id` is a Missing File (subscribes the caller).
    pub(crate) fn is_missing(&self, id: DownloadId) -> bool {
        self.missing.read().contains(&id)
    }

    /// Reloads the Done List from the database.
    pub(crate) fn refresh(&self) {
        let Some(store) = self.store.peek().clone() else {
            tracing::error!("no database to load the Done List from");
            return;
        };
        match load_done(&store) {
            Ok(list) => {
                // Logged here, once per reload, rather than on every render of the row.
                for download in list.iter().filter(|d| d.finished_at_ms.is_none()) {
                    tracing::error!(
                        download = download.id.0,
                        "a Done download has no finish time"
                    );
                }
                let mut rows = self.rows;
                *rows.write() = list;
            }
            Err(e) => {
                tracing::error!(error = %e, "could not load the Done List");
                self.toasts
                    .push_error(format!("Couldn't load the Done List ({e})."));
            }
        }
    }

    /// Takes a Done Download out of the database and the list; its file stays on disk.
    pub(crate) fn remove(&self, id: DownloadId) {
        let Some(store) = self.store.peek().clone() else {
            tracing::error!(
                download = id.0,
                "remove pressed but the database isn't open"
            );
            self.toasts.push_error(NO_DATABASE_REMOVE);
            return;
        };
        if let Err(e) = store.delete_download(id) {
            tracing::error!(download = id.0, error = %e, "could not remove the download");
            self.toasts
                .push_error(format!("Couldn't remove the download ({e})."));
            return;
        }
        let mut missing = self.missing;
        missing.write().remove(&id);
        tracing::info!(
            download = id.0,
            "download removed from the Done List; the file stays"
        );
        self.refresh();
    }
}

/// The Done Downloads, newest finished first.
fn load_done(store: &Store) -> Result<Vec<Download>, StoreError> {
    let mut done: Vec<Download> = store
        .list_downloads()?
        .into_iter()
        .filter(|d| d.state == DownloadState::Done)
        .collect();
    done.sort_by(|a, b| {
        b.finished_at_ms
            .cmp(&a.finished_at_ms)
            .then(b.id.0.cmp(&a.id.0))
    });
    Ok(done)
}

/// Creates the app-wide Done List and provides it as context. Call once in the root.
pub(crate) fn use_init_done_list(
    store: Option<Rc<Store>>,
    opener: OpenPath,
    toasts: Toasts,
) -> DoneList {
    let rows = use_state(Vec::new);
    let missing = use_state(HashSet::new);
    let store = use_state(|| store);
    let opener = use_state(|| opener);
    use_provide_context(|| DoneList {
        rows,
        missing,
        store,
        opener,
        toasts,
    })
}

/// Gets the Done List provided by the root.
pub(crate) fn use_done_list() -> DoneList {
    use_consume::<DoneList>()
}
