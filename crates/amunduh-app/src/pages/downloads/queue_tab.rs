//! The Queue tab (spec §7): Downloads that are Queued, Downloading, Failed or Cancelled.

use std::collections::HashSet;

use amunduh_core::download::{DownloadId, DownloadState};
use freya::prelude::*;

use super::queue_row::{RowContext, queue_row};
use crate::download_runner::use_download_runner;
use crate::tools_state::use_tools;
use crate::ui;

/// Shown while the Queue is empty.
pub(crate) const EMPTY: &str = "The Queue is empty. Add a video with Add to Queue.";

/// The Queue tab's toolbar and rows.
#[derive(PartialEq)]
pub(crate) struct QueueTab;

impl Component for QueueTab {
    fn render(&self) -> impl IntoElement {
        let colors = use_theme().read().colors.clone();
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
        let row_ctx = RowContext {
            runner,
            selected,
            can_download,
        };
        let mut rows: Vec<Element> = Vec::new();
        for download in &list {
            let waiting = runner.is_waiting(download.id);
            rows.push(queue_row(download, waiting, row_ctx, &colors));
        }
        let rows_area = if list.is_empty() {
            ui::empty_placeholder(&colors, EMPTY)
        } else {
            ScrollView::new()
                .expanded()
                .spacing(8.)
                .children(rows)
                .into_element()
        };
        rect()
            .expanded()
            .vertical()
            .content(Content::Flex)
            .spacing(8.)
            .child(toolbar)
            .child(
                rect()
                    .width(Size::fill())
                    .height(Size::flex(1.))
                    .child(rows_area),
            )
            .into_element()
    }
}
