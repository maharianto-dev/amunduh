//! The Filename Template builder: Token palette, template row and live preview.
use amunduh_core::filename_template::{FilenameTemplate, Part, PreviewData, Token};
use freya::prelude::*;

use crate::ui;

mod chip_row;

/// Shown instead of the preview when the template has no Tokens or text.
pub(crate) const EMPTY_MESSAGE: &str = "Add at least one Token or some text.";

/// Builds a Filename Template starting from `initial`. Every change that leaves a usable
/// (non-empty) template is reported to `on_change`; an empty one is shown but never reported.
#[derive(PartialEq)]
pub(crate) struct TemplateBuilder {
    /// The template shown when the builder first appears.
    pub(crate) initial: FilenameTemplate,
    /// Values the preview fills Tokens with.
    pub(crate) preview: PreviewData,
    /// Receives each non-empty edited template.
    pub(crate) on_change: EventHandler<FilenameTemplate>,
}

impl Component for TemplateBuilder {
    fn render(&self) -> impl IntoElement {
        let colors = use_theme().read().colors.clone();
        let parts = use_state(|| self.initial.parts().to_vec());
        let hover = use_state(|| None::<usize>);
        let dragging = *use_drag::<usize>().read();

        let on_change = self.on_change.clone();
        let mut shown = parts;
        let edit = EventHandler::new(move |next: Vec<Part>| {
            shown.set(next.clone());
            let template = FilenameTemplate::new(next);
            if !template.is_empty() {
                on_change.call(template);
            }
        });

        let current = FilenameTemplate::new(parts.read().clone());
        let status = if current.is_empty() {
            label()
                .text(EMPTY_MESSAGE)
                .color(colors.error)
                .into_element()
        } else {
            label().text(current.preview(&self.preview)).into_element()
        };

        rect()
            .vertical()
            .spacing(10.)
            .children([
                palette(parts, edit.clone()),
                chip_row::chip_row(parts, hover, dragging, edit),
                rect()
                    .vertical()
                    .width(Size::fill())
                    .spacing(6.)
                    .child(ui::sub_heading(&colors, "Preview"))
                    .child(ui::accent_frame(&colors).child(status))
                    .into_element(),
            ])
            .into_element()
    }
}

/// One button per Token (appends it) plus "+ Text" (appends an empty Literal).
fn palette(parts: State<Vec<Part>>, edit: EventHandler<Vec<Part>>) -> Element {
    let mut buttons: Vec<Element> = Token::ALL
        .into_iter()
        .map(|token| {
            let edit = edit.clone();
            Button::new()
                .compact()
                .on_press(move |_| {
                    let mut next = parts.peek().clone();
                    next.push(Part::Token(token));
                    edit.call(next);
                })
                .child(label().text(format!("+ {}", token.label())).max_lines(1))
                .into_element()
        })
        .collect();
    buttons.push(
        Button::new()
            .compact()
            .on_press(move |_| {
                let mut next = parts.peek().clone();
                next.push(Part::Literal(String::new()));
                edit.call(next);
            })
            .child(label().text("+ Text").max_lines(1))
            .into_element(),
    );
    rect()
        .horizontal()
        .width(Size::fill())
        .content(Content::wrap_spacing(6.))
        .spacing(6.)
        .children(buttons)
        .into_element()
}
