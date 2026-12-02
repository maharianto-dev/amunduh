//! Banners telling the user a Tool needs setting up.
use freya::prelude::*;

use crate::page::Page;

/// Message shown when yt-dlp is missing (blocking: downloads are off).
pub(crate) const YTDLP_MISSING: &str = "yt-dlp isn't set up, so downloads are turned off.";
/// Message shown when ffmpeg is missing (warning: merging formats are off).
pub(crate) const FFMPEG_MISSING: &str =
    "ffmpeg isn't set up, so formats that need merging are turned off.";

/// Whether the banner blocks a core feature or just warns about one.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum BannerKind {
    /// A core feature is unavailable; strong red styling.
    Blocking,
    /// An optional feature is unavailable; amber warning styling.
    Warning,
}

/// A full-width banner with a message and a button that opens Settings.
pub(crate) fn tool_banner(
    kind: BannerKind,
    message: &'static str,
    action: &'static str,
    mut page: State<Page>,
) -> Element {
    let background = match kind {
        BannerKind::Blocking => (170u8, 40u8, 40u8),
        BannerKind::Warning => (180u8, 120u8, 20u8),
    };
    rect()
        .horizontal()
        .content(Content::Flex)
        .cross_align(Alignment::Center)
        .padding(12.)
        .corner_radius(8.)
        .background(background)
        .color(Color::WHITE)
        .children([
            label().text(message).width(Size::flex(1.)).into_element(),
            Button::new()
                .compact()
                .on_press(move |_| page.set(Page::Settings))
                .child(action)
                .into_element(),
        ])
        .into_element()
}
