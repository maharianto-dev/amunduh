//! Play and Open folder on the Done tab (spec §7).

use std::path::{Path, PathBuf};

use amunduh_core::download::DownloadId;

use super::DoneList;

/// Shown when a Done Download has no saved file path.
const NO_PATH: &str = "This download has no saved file path. See the log for details.";
/// Shown when a button is pressed on a row that is no longer in the Done List.
const NOT_IN_LIST: &str = "This download is no longer in the Done List.";

impl DoneList {
    /// Opens a Done Download's file with the OS default player. A file that is gone
    /// becomes a Missing File: an error toast shows and its row is marked.
    pub(crate) fn play(&self, id: DownloadId) {
        let Some(path) = self.output_path(id, "Play") else {
            return;
        };
        let mut missing = self.missing;
        match path.try_exists() {
            Ok(true) => {
                missing.write().remove(&id);
                self.open(id, &path);
            }
            Ok(false) => {
                tracing::warn!(download = id.0, path = %path.display(), "the file to play is missing");
                missing.write().insert(id);
                self.toasts
                    .push_error(format!("The file is missing: {}", path.display()));
            }
            Err(e) => {
                tracing::error!(download = id.0, path = %path.display(), error = %e, "could not check the file");
                self.toasts
                    .push_error(format!("Couldn't check {} ({e}).", path.display()));
            }
        }
    }

    /// Opens the folder that holds a Done Download's file.
    pub(crate) fn open_folder(&self, id: DownloadId) {
        let Some(path) = self.output_path(id, "Open folder") else {
            return;
        };
        let Some(folder) = path.parent() else {
            tracing::error!(download = id.0, path = %path.display(), "the file path has no folder");
            self.toasts
                .push_error(format!("Couldn't find the folder of {}.", path.display()));
            return;
        };
        self.open(id, folder);
    }

    /// The saved file path of the Done Download `id`. When the row is gone or has
    /// no path, logs it, shows an error toast and returns None.
    fn output_path(&self, id: DownloadId, action: &str) -> Option<PathBuf> {
        let found = self
            .rows
            .peek()
            .iter()
            .find(|d| d.id == id)
            .map(|d| d.output_path.clone());
        let Some(path) = found else {
            tracing::error!(
                download = id.0,
                action,
                "pressed for a download not in the Done List"
            );
            self.toasts.push_error(NOT_IN_LIST);
            return None;
        };
        if path.is_none() {
            tracing::error!(
                download = id.0,
                action,
                "pressed for a Done download with no file path"
            );
            self.toasts.push_error(NO_PATH);
        }
        path
    }

    /// Hands `path` to the opener; a failure is logged and shown as an error toast.
    fn open(&self, id: DownloadId, path: &Path) {
        let opener = self.opener.peek().clone();
        match opener(path) {
            Ok(()) => tracing::info!(download = id.0, path = %path.display(), "opened"),
            Err(e) => {
                tracing::error!(download = id.0, path = %path.display(), error = %e, "could not open");
                self.toasts
                    .push_error(format!("Couldn't open {} ({e}).", path.display()));
            }
        }
    }
}
