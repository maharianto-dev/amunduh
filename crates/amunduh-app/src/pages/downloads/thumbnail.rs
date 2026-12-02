//! A Video's thumbnail, loaded from the network, with a placeholder while it
//! loads or when it can't be shown (spec §9).

use freya::prelude::*;

/// The thumbnail of Video `video_id` at `url`, drawn `width` x `height` px.
pub(crate) fn thumbnail(video_id: &str, url: Option<&str>, width: f32, height: f32) -> Element {
    let Some(url) = url else {
        return placeholder("No thumbnail", width, height);
    };
    match Url::parse(url) {
        Ok(parsed) => {
            let id = video_id.to_string();
            ImageViewer::new(parsed)
                .width(Size::px(width))
                .height(Size::px(height))
                .loading_placeholder(placeholder("Loading…", width, height))
                .error_renderer(move |err: String| {
                    tracing::warn!("thumbnail for {id} failed to load: {err}");
                    placeholder("No thumbnail", width, height)
                })
                .into_element()
        }
        Err(err) => {
            tracing::warn!("thumbnail URL {url:?} for {video_id} is invalid: {err}");
            placeholder("No thumbnail", width, height)
        }
    }
}

/// The box shown while a thumbnail is loading, when it fails to load, or when there is no URL.
fn placeholder(text: &'static str, width: f32, height: f32) -> Element {
    rect()
        .width(Size::px(width))
        .height(Size::px(height))
        .corner_radius(6.)
        .background((60, 60, 70))
        .main_align(Alignment::Center)
        .cross_align(Alignment::Center)
        .child(label().text(text).font_size(12.))
        .into_element()
}
