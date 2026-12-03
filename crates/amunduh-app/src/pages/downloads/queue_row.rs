//! One row of the Queue tab (spec §7).

use std::collections::HashSet;

use amunduh_core::download::{Download, DownloadId, DownloadState};
use freya::prelude::*;

use super::thumbnail::{ThumbnailSize, thumbnail};
use crate::download_runner::DownloadRunner;

/// Shown after "Queued" for a Download that will start when the running one ends.
pub(crate) const WAITING: &str = "Queued · waiting its turn";

/// What every Queue row needs besides its Download.
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct RowContext {
    pub(crate) runner: DownloadRunner,
    /// The ticked rows; only Queued rows can be ticked.
    pub(crate) selected: State<HashSet<DownloadId>>,
    pub(crate) can_download: bool,
}

/// A row: checkbox, thumbnail, title, Format Choice summary and state; the
/// error for a Failed one; Retry for Failed/Cancelled; Remove unless it is running.
/// Pressing the left part of a Queued row toggles it in `ctx.selected`.
pub(crate) fn queue_row(
    download: &Download,
    waiting: bool,
    ctx: RowContext,
    colors: &ColorsSheet,
) -> Element {
    let RowContext {
        runner,
        selected,
        can_download,
    } = ctx;
    let id = download.id;
    let queued = download.state == DownloadState::Queued;
    let is_selected = queued && selected.read().contains(&id);
    let mut text = rect()
        .vertical()
        .spacing(4.)
        .width(Size::px(300.))
        .child(label().text(download.title.clone()))
        .child(
            label()
                .text(download.format_choice.summary())
                .font_size(12.),
        )
        .child(
            label()
                .text(state_text(download.state, waiting))
                .font_size(12.),
        );
    if download.state == DownloadState::Failed
        && let Some(message) = &download.error_message
    {
        text = text.child(
            label()
                .text(message.clone())
                .font_size(12.)
                .color(colors.error),
        );
    }
    let mut pick = Tile::new()
        .child(Checkbox::new().selected(is_selected))
        .child(thumbnail(
            &download.video_id,
            download.thumbnail_url.as_deref(),
            ThumbnailSize::ROW,
        ))
        .child(text);
    if queued {
        pick = pick.on_select(move |_| toggle(selected, id));
    }
    let mut row = rect()
        .key(id.0)
        .horizontal()
        .width(Size::fill())
        .content(Content::Flex)
        .spacing(8.)
        .padding((6., 10., 6., 6.))
        .corner_radius(8.)
        .cross_align(Alignment::Center)
        .background(colors.background)
        .border(Border::new().fill(colors.border).width(1.))
        .child(pick);
    if matches!(
        download.state,
        DownloadState::Failed | DownloadState::Cancelled
    ) {
        row = row.child(
            Button::new()
                .enabled(can_download)
                .on_press(move |_| runner.retry(id))
                .child("Retry"),
        );
    }
    if download.state != DownloadState::Downloading {
        row = row.child(
            Button::new()
                .on_press(move |_| runner.remove(id))
                .child("Remove"),
        );
    }
    row.into_element()
}

fn toggle(mut selected: State<HashSet<DownloadId>>, id: DownloadId) {
    let mut set = selected.write();
    if !set.remove(&id) {
        set.insert(id);
    }
}

fn state_text(state: DownloadState, waiting: bool) -> String {
    if state == DownloadState::Queued && waiting {
        WAITING.to_string()
    } else {
        state.label().to_string()
    }
}
