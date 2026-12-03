use amunduh_core::video_metadata::{VideoMetadata, format_duration};
use freya::prelude::*;

use super::thumbnail::{ThumbnailSize, thumbnail};

/// The Video Metadata card shown after a successful fetch.
///
/// A horizontal card: the thumbnail on the left, the text column
/// (title, channel, and duration when known) on the right.
pub(crate) fn metadata_card(meta: &VideoMetadata, colors: &ColorsSheet) -> Element {
    let mut text_column: Vec<Element> = vec![
        label()
            .text(meta.title.clone())
            .font_size(18.)
            .into_element(),
        label().text(meta.channel.clone()).into_element(),
    ];
    if let Some(secs) = meta.duration_secs {
        text_column.push(label().text(format_duration(secs)).into_element());
    }
    rect()
        .horizontal()
        .spacing(8.)
        .cross_align(Alignment::Center)
        .padding(12.)
        .corner_radius(8.)
        .background(colors.background)
        .border(Border::new().fill(colors.border).width(1.))
        .child(thumbnail(
            &meta.id,
            meta.thumbnail_url.as_deref(),
            ThumbnailSize::CARD,
        ))
        .child(rect().vertical().spacing(4.).children(text_column))
        .into_element()
}
