//! The overlay component that renders the toast stack in the window's top-right corner.
use freya::prelude::*;

use crate::palette::CARD_BACKGROUND;
use crate::toasts::{ToastKind, Toasts};

/// Renders all current toasts as an overlay column in the window's top-right corner.
#[derive(PartialEq)]
pub struct ToastStack {
    /// The app-wide toast store rendered by this overlay.
    pub toasts: Toasts,
}

impl Component for ToastStack {
    fn render(&self) -> impl IntoElement {
        let toasts = self.toasts;
        rect()
            .layer(Layer::Overlay)
            .position(Position::new_global().top(16.).right(16.))
            .width(Size::px(320.))
            .vertical()
            .spacing(8.)
            .children(self.toasts.items().into_iter().map(move |toast| {
                let id = toast.id;
                let background = match toast.kind {
                    ToastKind::Info => CARD_BACKGROUND,
                    ToastKind::Error => (170, 40, 40),
                };
                rect()
                    .key(id)
                    .horizontal()
                    .content(Content::Flex)
                    .cross_align(Alignment::Center)
                    .padding(12.)
                    .corner_radius(8.)
                    .background(background)
                    .color(Color::WHITE)
                    .children([
                        label()
                            .text(toast.message)
                            .width(Size::flex(1.))
                            .into_element(),
                        Button::new()
                            .flat()
                            .compact()
                            .on_press(move |_| toasts.dismiss(id))
                            .child("×")
                            .into_element(),
                    ])
            }))
    }
}
