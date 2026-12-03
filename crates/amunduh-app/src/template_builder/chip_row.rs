//! The template row: draggable chips with a ×, editable Literals and the fixed `.ext` suffix.
use amunduh_core::filename_template::Part;
use freya::prelude::*;

const CHIP_HEIGHT: f32 = 36.;
const CHIP_BACKGROUND: (u8, u8, u8) = (70, 70, 90);
const CHIP_DIMMED: (u8, u8, u8) = (45, 45, 55);

/// Moves the part at `from` to just before the part currently at `to` (`to == len` = the end).
pub(super) fn reorder(parts: &mut Vec<Part>, from: usize, to: usize) {
    if from == to || from + 1 == to {
        return;
    }
    let item = parts.remove(from);
    let to = if from < to { to - 1 } else { to };
    parts.insert(to, item);
}

/// The row of chips. Every change is passed to `on_edit` as the full new list of parts;
/// the caller decides whether to keep it.
pub(super) fn chip_row(
    parts: State<Vec<Part>>,
    hover: State<Option<usize>>,
    dragging: Option<usize>,
    on_edit: EventHandler<Vec<Part>>,
) -> Element {
    let current = parts.read().clone();
    let hovered = *hover.read();
    let mut slots: Vec<Element> = Vec::new();
    for (i, part) in current.iter().enumerate() {
        let content = chip(parts, i, part, dragging == Some(i), on_edit.clone());
        let active = hovered == Some(i) && dragging.is_some();
        slots.push(drop_slot(parts, hover, i, active, content, on_edit.clone()));
    }
    let len = current.len();
    let end = rect()
        .width(Size::px(24.))
        .height(Size::px(CHIP_HEIGHT))
        .into_element();
    let active = hovered == Some(len) && dragging.is_some();
    slots.push(drop_slot(parts, hover, len, active, end, on_edit));
    slots.push(ext_chip());
    // Wraps, so long templates stay inside the page instead of running under the scrollbar.
    rect()
        .horizontal()
        .width(Size::fill())
        .content(Content::wrap_spacing(4.))
        .spacing(4.)
        .cross_align(Alignment::Center)
        .children(slots)
        .into_element()
}

/// Dropping a chip here inserts it before `content` (or at the end for the trailing slot).
fn drop_slot(
    parts: State<Vec<Part>>,
    mut hover: State<Option<usize>>,
    slot: usize,
    active: bool,
    content: Element,
    on_edit: EventHandler<Vec<Part>>,
) -> Element {
    let mut drop_hover = hover;
    DropZone::new(move |from: usize| {
        let mut next = parts.peek().clone();
        reorder(&mut next, from, slot);
        drop_hover.set(None);
        on_edit.call(next);
    })
    .on_drag_over(move |over: bool| {
        if over {
            hover.set(Some(slot));
        } else if *hover.peek() == Some(slot) {
            hover.set(None);
        }
    })
    .child(
        rect()
            .horizontal()
            .cross_align(Alignment::Center)
            .child(indicator(active))
            .child(content),
    )
    .into_element()
}

/// Thin bar showing where a dragged chip will land.
fn indicator(active: bool) -> Element {
    let background = if active {
        (25u8, 189, 125, 1.0f32)
    } else {
        (0u8, 0, 0, 0.0f32)
    };
    rect()
        .width(Size::px(4.))
        .height(Size::px(CHIP_HEIGHT))
        .background(background)
        .into_element()
}

/// One chip: a drag grip (with the Token name), a text field for Literals, and a × button.
fn chip(
    parts: State<Vec<Part>>,
    index: usize,
    part: &Part,
    dimmed: bool,
    on_edit: EventHandler<Vec<Part>>,
) -> Element {
    let name = match part {
        Part::Token(token) => token.label().to_string(),
        Part::Literal(text) => format!("\"{text}\""),
    };
    let mut grip: Vec<Element> = vec![label().text("⠿").into_element()];
    if let Part::Token(token) = part {
        grip.push(label().text(token.label()).max_lines(1).into_element());
    }
    let ghost = rect()
        .padding((8., 12.))
        .height(Size::px(CHIP_HEIGHT))
        .corner_radius(6.)
        .background(CHIP_BACKGROUND)
        .color(Color::WHITE)
        .center()
        .opacity(0.6)
        .child(label().text(name));
    let drag = DragZone::new(index).drag_element(ghost).child(
        rect()
            .horizontal()
            .spacing(6.)
            .cross_align(Alignment::Center)
            .children(grip),
    );

    let mut children: Vec<Element> = vec![drag.into_element()];
    if let Part::Literal(text) = part {
        let edit = on_edit.clone();
        let value = WritableSetter::new(text.clone(), move |new_text: String| {
            // yt-dlp only cleans Token values; a separator in a Literal would create folders.
            if new_text.contains(['/', '\\']) {
                return;
            }
            let mut next = parts.peek().clone();
            next[index] = Part::Literal(new_text);
            edit.call(next);
        });
        children.push(
            Input::new(value)
                .placeholder("text")
                .width(Size::px(120.))
                .into_element(),
        );
    }
    children.push(
        Button::new()
            .compact()
            .on_press(move |_| {
                let mut next = parts.peek().clone();
                next.remove(index);
                on_edit.call(next);
            })
            .child("×")
            .into_element(),
    );

    let background = if dimmed { CHIP_DIMMED } else { CHIP_BACKGROUND };
    rect()
        .horizontal()
        .spacing(6.)
        .padding((4., 8.))
        .height(Size::px(CHIP_HEIGHT))
        .corner_radius(6.)
        .cross_align(Alignment::Center)
        .background(background)
        .color(Color::WHITE)
        .children(children)
        .into_element()
}

/// The `.ext` suffix: always present, can't be dragged or removed.
fn ext_chip() -> Element {
    rect()
        .padding((8., 12.))
        .height(Size::px(CHIP_HEIGHT))
        .corner_radius(6.)
        .background(CHIP_DIMMED)
        .color(Color::WHITE)
        .center()
        .child(label().text(".ext"))
        .into_element()
}

#[cfg(test)]
mod tests {
    use super::*;
    use amunduh_core::filename_template::Token;

    fn lit(s: &str) -> Part {
        Part::Literal(s.to_string())
    }

    #[test]
    fn reorder_moves_before_target_and_to_end() {
        let mut parts = vec![Part::Token(Token::Title), lit("-"), Part::Token(Token::Id)];
        reorder(&mut parts, 2, 0);
        assert_eq!(
            parts,
            vec![Part::Token(Token::Id), Part::Token(Token::Title), lit("-")]
        );
        reorder(&mut parts, 0, 3);
        assert_eq!(
            parts,
            vec![Part::Token(Token::Title), lit("-"), Part::Token(Token::Id)]
        );
    }

    #[test]
    fn dropping_on_itself_or_next_slot_changes_nothing() {
        let mut parts = vec![lit("a"), lit("b")];
        reorder(&mut parts, 0, 0);
        reorder(&mut parts, 0, 1);
        assert_eq!(parts, vec![lit("a"), lit("b")]);
    }
}
