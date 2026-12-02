//! A Video's thumbnail, loaded from the network, with a placeholder while it
//! loads or when it can't be shown (spec §9).

use freya::prelude::*;

/// How big a thumbnail is drawn, in px.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ThumbnailSize {
    pub(crate) width: f32,
    pub(crate) height: f32,
}

impl ThumbnailSize {
    /// On the Video Metadata card.
    pub(crate) const CARD: Self = Self {
        width: 160.,
        height: 90.,
    };
    /// On a Queue row.
    pub(crate) const ROW: Self = Self {
        width: 96.,
        height: 54.,
    };
}

/// The thumbnail of Video `video_id` at `url`, drawn at `size`.
pub(crate) fn thumbnail(video_id: &str, url: Option<&str>, size: ThumbnailSize) -> Element {
    let Some(url) = url else {
        return placeholder("No thumbnail", size);
    };
    match Url::parse(url) {
        Ok(parsed) => {
            let id = video_id.to_string();
            ImageViewer::new(parsed)
                .width(Size::px(size.width))
                .height(Size::px(size.height))
                .loading_placeholder(placeholder("Loading…", size))
                .error_renderer(move |err: String| {
                    tracing::warn!("thumbnail for {id} failed to load: {err}");
                    placeholder("No thumbnail", size)
                })
                .into_element()
        }
        Err(err) => {
            tracing::warn!("thumbnail URL {url:?} for {video_id} is invalid: {err}");
            placeholder("No thumbnail", size)
        }
    }
}

/// The box shown while a thumbnail is loading, when it fails to load, or when there is no URL.
fn placeholder(text: &'static str, size: ThumbnailSize) -> Element {
    rect()
        .width(Size::px(size.width))
        .height(Size::px(size.height))
        .corner_radius(6.)
        .background((60, 60, 70))
        .main_align(Alignment::Center)
        .cross_align(Alignment::Center)
        .child(label().text(text).font_size(12.))
        .into_element()
}
