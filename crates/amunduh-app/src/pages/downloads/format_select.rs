//! One Format Choice dropdown (Video or Audio), spec §4.
use amunduh_core::format::FormatChoice;
use amunduh_core::format_menu::{FormatOption, Side, is_enabled, pick};
use freya::prelude::*;

/// Text color of entries that can't be picked (would need Merging without ffmpeg, or leave both sides empty).
const DISABLED_TEXT: (u8, u8, u8) = (140, 140, 140);

/// Text color of the error shown when the saved default isn't one of this video's options.
const UNAVAILABLE_TEXT: (u8, u8, u8) = (255, 140, 140);

/// A titled dropdown listing `options` for one `side` of `choice`.
pub(crate) fn format_select(
    title: &'static str,
    side: Side,
    options: &[FormatOption],
    mut choice: State<FormatChoice>,
    can_merge: bool,
) -> Element {
    let current = choice.read().clone();
    let selected = match side {
        Side::Video => current.video(),
        Side::Audio => current.audio(),
    };
    let Some(selected_label) = options
        .iter()
        .find(|option| option.selection.as_ref() == selected)
        .map(|option| option.label.clone())
    else {
        return label()
            .text(format!(
                "{title}: the saved default format isn't offered for this video."
            ))
            .color(UNAVAILABLE_TEXT)
            .into_element();
    };

    let items: Vec<MenuItem> = options
        .iter()
        .map(|option| {
            let item = MenuItem::new().selected(option.selection.as_ref() == selected);
            if is_enabled(&current, side, option, can_merge) {
                let text = option.label.clone();
                let option = option.clone();
                item.on_press(move |_| {
                    let next = pick(&choice.peek(), side, &option)
                        .expect("an enabled entry always gives a valid choice");
                    choice.set(next);
                })
                .child(text)
            } else {
                item.child(label().text(option.label.clone()).color(DISABLED_TEXT))
            }
        })
        .collect();

    rect()
        .horizontal()
        .spacing(8.)
        .cross_align(Alignment::Center)
        .child(label().text(title).width(Size::px(60.)))
        .child(Select::new().selected_item(selected_label).children(items))
        .into_element()
}
