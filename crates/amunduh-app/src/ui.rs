//! Shared spacing, cards and headings, so every page looks the same in light and dark theme.
use freya::prelude::*;

/// Space between cards on a page.
pub(crate) const PAGE_GAP: f32 = 16.;
/// Padding inside a card.
pub(crate) const CARD_PADDING: f32 = 16.;
/// Space between items inside a card.
pub(crate) const CARD_GAP: f32 = 12.;
/// Corner radius of cards and framed boxes.
pub(crate) const CARD_RADIUS: f32 = 8.;

/// A full-width card: subtle surface background, 1px theme border, rounded, padded, vertical.
pub(crate) fn card(colors: &ColorsSheet) -> Rect {
    rect()
        .vertical()
        .width(Size::fill())
        .padding(CARD_PADDING)
        .spacing(CARD_GAP)
        .corner_radius(CARD_RADIUS)
        .background(colors.surface_tertiary)
        .border(Border::new().fill(colors.border).width(1.))
}

/// A card with a section heading on top followed by `children`.
pub(crate) fn section_card(colors: &ColorsSheet, title: &str, children: Vec<Element>) -> Element {
    card(colors)
        .child(section_heading(colors, title))
        .children(children)
        .into_element()
}

/// A framed box that draws attention: 1px border in the theme primary color, rounded, padding 12.
pub(crate) fn accent_frame(colors: &ColorsSheet) -> Rect {
    rect()
        .vertical()
        .width(Size::fill())
        .padding(12.)
        .corner_radius(CARD_RADIUS)
        .border(Border::new().fill(colors.primary).width(1.))
}

/// Page title: 22px semi-bold, primary text color.
pub(crate) fn page_title(colors: &ColorsSheet, text: &str) -> Element {
    label()
        .font_size(22.)
        .font_weight(FontWeight::SEMI_BOLD)
        .color(colors.text_primary)
        .text(text.to_string())
        .into_element()
}

/// Section heading inside a card: 16px semi-bold, primary text color.
pub(crate) fn section_heading(colors: &ColorsSheet, text: &str) -> Element {
    label()
        .font_size(16.)
        .font_weight(FontWeight::SEMI_BOLD)
        .color(colors.text_primary)
        .text(text.to_string())
        .into_element()
}

/// Sub-heading for a field group inside a section: 13px semi-bold, secondary text color.
pub(crate) fn sub_heading(colors: &ColorsSheet, text: &str) -> Element {
    label()
        .font_size(13.)
        .font_weight(FontWeight::SEMI_BOLD)
        .color(colors.text_secondary)
        .text(text.to_string())
        .into_element()
}

/// Helper text under a heading: secondary text color, default size.
pub(crate) fn muted(colors: &ColorsSheet, text: &str) -> Element {
    label()
        .color(colors.text_secondary)
        .text(text.to_string())
        .into_element()
}

/// Placeholder filling an empty list area: theme background, rounded, `text` centered in secondary color.
pub(crate) fn empty_placeholder(colors: &ColorsSheet, text: &str) -> Element {
    rect()
        .expanded()
        .center()
        .corner_radius(CARD_RADIUS)
        .background(colors.background)
        .child(muted(colors, text))
        .into_element()
}
