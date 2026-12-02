use freya::prelude::*;

/// Placeholder downloads page shown until the real download UI lands.
pub(crate) fn downloads_page() -> Element {
    rect()
        .expanded()
        .vertical()
        .spacing(8.)
        .children([
            label().text("Downloads").font_size(24.).into_element(),
            label()
                .text("Your downloads will appear here.")
                .into_element(),
        ])
        .into_element()
}
