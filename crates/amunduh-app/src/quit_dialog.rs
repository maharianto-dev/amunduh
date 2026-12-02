//! Asks before quitting while a Download runs (spec §6).

use freya::prelude::*;

use crate::download_runner::use_download_runner;
use crate::palette::CARD_BACKGROUND;

/// The question shown when the window is closed during a Download (exact text; tests match it).
pub(crate) const QUIT_PROMPT: &str = "A download is in progress. Quit and cancel it?";

/// A full-window overlay with the quit question; empty while it isn't asked.
#[derive(PartialEq)]
pub(crate) struct QuitDialog;

impl Component for QuitDialog {
    fn render(&self) -> impl IntoElement {
        let runner = use_download_runner();
        if !runner.quit_prompt_open() {
            return rect().into_element();
        }
        rect()
            .layer(Layer::Overlay)
            .position(Position::new_global().top(0.).left(0.))
            .expanded()
            .background((0, 0, 0, 160))
            .center()
            .child(
                rect()
                    .vertical()
                    .spacing(16.)
                    .padding(24.)
                    .corner_radius(8.)
                    .background(CARD_BACKGROUND)
                    .color(Color::WHITE)
                    .child(label().text(QUIT_PROMPT))
                    .child(
                        rect()
                            .horizontal()
                            .spacing(8.)
                            .child(
                                Button::new()
                                    .on_press(move |_| runner.confirm_quit())
                                    .child("Quit"),
                            )
                            .child(
                                Button::new()
                                    .on_press(move |_| runner.dismiss_quit())
                                    .child("Keep downloading"),
                            ),
                    ),
            )
            .into_element()
    }
}
