//! One row of the Done tab (spec §7).

use amunduh_core::download::Download;
use freya::prelude::*;
use jiff::tz::TimeZone;

use super::finished_time::finished_text;
use super::speed_readout::summary_text;
use super::thumbnail::{ThumbnailSize, thumbnail};
use crate::done_list::DoneList;

/// Shown when a Done Download has no saved finish time (logged when the list loads).
const NO_FINISH_TIME: &str = "No finish time was saved";
/// Shown when no speed was reported during the run, so nothing (not even the size) was recorded.
const NO_SUMMARY: &str = "No Speed Summary or file size was recorded";
/// Marks a row whose file was gone when Play was pressed.
pub(crate) const FILE_MISSING: &str = "File missing";

/// A row: thumbnail, title, finish time and Speed Summary (which ends with the
/// file size), the saved path, then Play, Open folder and Remove, and
/// "File missing" for a Missing File.
pub(super) fn done_row(
    download: &Download,
    missing: bool,
    done: DoneList,
    colors: &ColorsSheet,
) -> Element {
    let id = download.id;
    let mut text = rect()
        .vertical()
        .spacing(4.)
        .width(Size::flex(1.))
        .min_width(Size::px(220.))
        .child(label().text(download.title.clone()))
        .child(finish_line(download, colors));
    let summary = match &download.speed_summary {
        Some(summary) => summary_text(summary),
        None => NO_SUMMARY.to_string(),
    };
    text = text.child(label().text(summary).font_size(12.));
    if let Some(path) = &download.output_path {
        text = text.child(
            label()
                .text(format!("Saved to {}", path.display()))
                .font_size(12.),
        );
    }
    if missing {
        text = text.child(
            label()
                .text(FILE_MISSING)
                .font_size(12.)
                .color(colors.error),
        );
    }
    rect()
        .key(download.id.0)
        .horizontal()
        .width(Size::fill())
        .content(Content::Flex)
        .spacing(8.)
        .padding((6., 10., 6., 6.))
        .corner_radius(8.)
        .cross_align(Alignment::Center)
        .background(colors.background)
        .border(Border::new().fill(colors.border).width(1.))
        .child(thumbnail(
            &download.video_id,
            download.thumbnail_url.as_deref(),
            ThumbnailSize::ROW,
        ))
        .child(text)
        .child(Button::new().on_press(move |_| done.play(id)).child("Play"))
        .child(
            Button::new()
                .on_press(move |_| done.open_folder(id))
                .child("Open folder"),
        )
        .child(
            Button::new()
                .on_press(move |_| done.remove(id))
                .child("Remove"),
        )
        .into_element()
}

/// "Finished 2026-12-03 14:05" in the user's time zone, or the problem in error colour.
fn finish_line(download: &Download, colors: &ColorsSheet) -> Element {
    let problem = match download
        .finished_at_ms
        .map(|ms| finished_text(ms, TimeZone::system()))
    {
        Some(Ok(text)) => return label().text(text).font_size(12.).into_element(),
        Some(Err(e)) => format!("Couldn't read the finish time ({e})"),
        None => NO_FINISH_TIME.to_string(),
    };
    label()
        .text(problem)
        .font_size(12.)
        .color(colors.error)
        .into_element()
}
