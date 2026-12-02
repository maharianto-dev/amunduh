//! One row of the Queue tab (spec §7).

use std::collections::HashSet;

use amunduh_core::download::{Download, DownloadId, DownloadState};
use freya::prelude::*;

use super::thumbnail::thumbnail;
use crate::download_runner::DownloadRunner;

/// The color of error text.
const ERROR_TEXT: (u8, u8, u8) = (255, 140, 140);
/// Shown after "Queued" for a Download that will start when the running one ends.
pub(crate) const WAITING: &str = "Queued · waiting its turn";

/// A row: checkbox, thumbnail, title, Format Choice summary and state; the
/// error for a Failed one; Retry for Failed/Cancelled; Remove unless it is running.
/// Pressing the left part toggles the row in `selected`.
pub(crate) fn queue_row(
    download: &Download,
    selected: State<HashSet<DownloadId>>,
    waiting: bool,
    can_download: bool,
    runner: DownloadRunner,
) -> Element {
    let id = download.id;
    let is_selected = selected.read().contains(&id);
    let mut text = rect()
        .vertical()
        .spacing(4.)
        .width(Size::px(400.))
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
                .color(ERROR_TEXT),
        );
    }
    let pick = Tile::new()
        .on_select(move |_| toggle(selected, id))
        .child(Checkbox::new().selected(is_selected))
        .child(thumbnail(
            &download.video_id,
            download.thumbnail_url.as_deref(),
            96.,
            54.,
        ))
        .child(text);
    let mut row = rect()
        .key(id.0)
        .horizontal()
        .spacing(8.)
        .padding(4.)
        .corner_radius(8.)
        .cross_align(Alignment::Center)
        .background((40, 40, 48))
        .color(Color::WHITE)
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
