use amunduh_core::format_menu::initial_choice;
use amunduh_core::tools::{Tool, ToolStatus};
use freya::prelude::*;

use super::format_choice_form::FormatChoiceForm;
use super::metadata_card::metadata_card;
use super::video_fetch::{FetchState, INVALID_INPUT, VideoFetch};
use crate::page::Page;
use crate::settings_state::use_settings;
use crate::tools_state::use_tools;

/// The URL input row: a text field plus a Fetch button, with the
/// fetch result (error, loading, or Video Metadata card) below.
#[derive(PartialEq)]
pub(crate) struct VideoEntry {
    /// Lets the ffmpeg hint open Settings.
    pub(crate) page: State<Page>,
    /// The fetch state, owned by the page so Download now can read the loaded Video.
    pub(crate) fetch: VideoFetch,
}

impl Component for VideoEntry {
    fn render(&self) -> impl IntoElement {
        let colors = use_theme().read().colors.clone();
        let tools = use_tools();
        let ytdlp = match tools.status(Tool::YtDlp) {
            ToolStatus::Ready { path, .. } => Some(path),
            _ => None,
        };
        let ytdlp_ready = ytdlp.is_some();
        let fetch = self.fetch;
        let text = use_state(String::new);
        let current = fetch.current();
        let can_merge = tools.can_merge();
        let default_format = use_settings().current().format;

        let submit = move |value: String| {
            if let Some(path) = ytdlp.as_ref() {
                fetch.submit(
                    &value,
                    path.clone(),
                    initial_choice(&default_format, can_merge),
                );
            }
        };

        let mut children: Vec<Element> = Vec::new();
        children.push(
            rect()
                .horizontal()
                .width(Size::fill())
                .content(Content::Flex)
                .spacing(8.)
                .cross_align(Alignment::Center)
                .child(
                    Input::new(text)
                        .placeholder("Paste a YouTube link or video ID")
                        .width(Size::flex(1.))
                        .enabled(ytdlp_ready)
                        .on_submit(submit.clone()),
                )
                .child(
                    Button::new()
                        .enabled(ytdlp_ready && !matches!(current, FetchState::Loading))
                        .on_press(move |_| submit(text.peek().clone()))
                        .child("Fetch"),
                )
                .into_element(),
        );
        match current {
            FetchState::Idle => {}
            FetchState::Invalid => {
                children.push(error_label(INVALID_INPUT, &colors));
            }
            FetchState::Loading => {
                children.push(label().text("Fetching video details…").into_element());
            }
            FetchState::Failed(msg) => {
                children.push(error_label(&msg, &colors));
            }
            FetchState::Loaded(meta) => {
                children.push(metadata_card(&meta, &colors));
                // Keyed by video id so a new video starts from a fresh Format Choice.
                let key = meta.id.clone();
                children.push(
                    rect()
                        .key(key)
                        .child(FormatChoiceForm {
                            meta,
                            page: self.page,
                            choice: fetch.choice(),
                        })
                        .into_element(),
                );
            }
        }
        rect()
            .vertical()
            .spacing(8.)
            .children(children)
            .into_element()
    }
}

/// The error label shown under the URL input.
fn error_label(text: &str, colors: &ColorsSheet) -> Element {
    label()
        .text(text.to_owned())
        .font_size(16.)
        .color(colors.error)
        .into_element()
}
