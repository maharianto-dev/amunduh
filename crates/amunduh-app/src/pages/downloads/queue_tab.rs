//! The Queue tab (spec §7): Downloads that are Queued, Downloading, Failed or Cancelled.

use std::collections::HashSet;

use amunduh_core::download::{DownloadId, DownloadState};
use freya::prelude::*;

use super::queue_row::{RowContext, queue_row};
use crate::download_runner::use_download_runner;
use crate::tools_state::use_tools;

/// Shown while the Queue is empty.
pub(crate) const EMPTY: &str = "The Queue is empty. Add a video with Add to Queue.";

/// The Queue section under the run panel.
#[derive(PartialEq)]
pub(crate) struct QueueTab;

impl Component for QueueTab {
    fn render(&self) -> impl IntoElement {
        let runner = use_download_runner();
        let can_download = use_tools().can_download();
        let mut selected = use_state(HashSet::<DownloadId>::new);
        let list = runner.queue_list();
        let has_queued = list.iter().any(|d| d.state == DownloadState::Queued);
        let chosen: Vec<DownloadId> = list
            .iter()
            .filter(|d| d.state == DownloadState::Queued && selected.read().contains(&d.id))
            .map(|d| d.id)
            .collect();
        let toolbar = rect()
            .horizontal()
            .spacing(8.)
            .cross_align(Alignment::Center)
            .child(label().text("Queue").font_size(18.))
            .child(
                Button::new()
                    .enabled(can_download && !chosen.is_empty())
                    .on_press(move |_| {
                        runner.download_selected(&chosen);
                        selected.write().clear();
                    })
                    .child("Download selected"),
            )
            .child(
                Button::new()
                    .enabled(can_download && has_queued)
                    .on_press(move |_| runner.download_all())
                    .child("Download all"),
            )
            .child(
                Button::new()
                    .enabled(runner.has_waiting())
                    .on_press(move |_| runner.stop_queue())
                    .child("Stop queue"),
            );
        let mut column = rect().vertical().spacing(8.).child(toolbar);
        if list.is_empty() {
            column = column.child(label().text(EMPTY));
        }
        let row_ctx = RowContext {
            runner,
            selected,
            can_download,
        };
        for download in &list {
            let waiting = runner.is_waiting(download.id);
            column = column.child(queue_row(download, waiting, row_ctx));
        }
        column.into_element()
    }
}
