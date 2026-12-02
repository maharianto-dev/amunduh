use amunduh_core::video_metadata::{VideoMetadata, format_duration};
use freya::prelude::*;

/// The Video Metadata card shown after a successful fetch.
///
/// A horizontal card: the thumbnail on the left, the text column
/// (title, channel, and duration when known) on the right.
pub(crate) fn metadata_card(meta: &VideoMetadata) -> Element {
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
        .background((40, 40, 48))
        .color(Color::WHITE)
        .child(thumbnail(meta))
        .child(rect().vertical().spacing(4.).children(text_column))
        .into_element()
}

/// The 160x90 px placeholder shown while a thumbnail is loading,
/// when it fails to load, or when there is no thumbnail URL.
fn thumbnail_placeholder(text: &'static str) -> Element {
    rect()
        .width(Size::px(160.))
        .height(Size::px(90.))
        .corner_radius(6.)
        .background((60, 60, 70))
        .main_align(Alignment::Center)
        .cross_align(Alignment::Center)
        .child(label().text(text).font_size(12.))
        .into_element()
}

/// The thumbnail on the left of the card, loaded from the network.
fn thumbnail(meta: &VideoMetadata) -> Element {
    let Some(url) = &meta.thumbnail_url else {
        return thumbnail_placeholder("No thumbnail");
    };
    match Url::parse(url) {
        Ok(parsed) => {
            let id = meta.id.clone();
            ImageViewer::new(parsed)
                .width(Size::px(160.))
                .height(Size::px(90.))
                .loading_placeholder(thumbnail_placeholder("Loading…"))
                .error_renderer(move |err: String| {
                    tracing::warn!("thumbnail for {id} failed to load: {err}");
                    thumbnail_placeholder("No thumbnail")
                })
                .into_element()
        }
        Err(err) => {
            tracing::warn!("thumbnail URL {url:?} for {} is invalid: {err}", meta.id);
            thumbnail_placeholder("No thumbnail")
        }
    }
}
