use freya::prelude::*;

/// Placeholder settings page shown until the real settings UI lands.
pub(crate) fn settings_page() -> Element {
    rect()
        .expanded()
        .vertical()
        .spacing(8.)
        .children([
            label().text("Settings").font_size(24.).into_element(),
            label().text("Settings will appear here.").into_element(),
        ])
        .into_element()
}
