use freya::prelude::*;

/// Footer bar shown at the bottom of every page.
pub(crate) fn footer() -> Element {
    rect()
        .expanded()
        .height(Size::px(32.))
        .main_align(Alignment::Center)
        .cross_align(Alignment::Center)
        .child(label().text("Created by maharianto · 2026").font_size(12.))
        .into_element()
}
