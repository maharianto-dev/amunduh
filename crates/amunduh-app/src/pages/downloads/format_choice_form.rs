//! The Video and Audio dropdowns for the loaded Video (spec §4).
use amunduh_core::format_menu::{Side, audio_options, initial_choice, video_options};
use amunduh_core::video_metadata::VideoMetadata;
use freya::prelude::*;

use super::format_select::format_select;
use crate::page::Page;
use crate::settings_state::use_settings;
use crate::tools_state::use_tools;

/// Hint under the dropdowns while ffmpeg is missing.
pub(crate) const MERGING_HINT: &str =
    "Choices that need merging are turned off until ffmpeg is set up.";

/// The Format Choice controls for one loaded Video.
#[derive(PartialEq)]
pub(crate) struct FormatChoiceForm {
    pub(crate) meta: VideoMetadata,
    pub(crate) page: State<Page>,
}

impl Component for FormatChoiceForm {
    fn render(&self) -> impl IntoElement {
        let can_merge = use_tools().can_merge();
        let default = use_settings().current().format;
        // The Format Choice for this Download; the Download form (#10) will read it.
        let choice = use_state(|| initial_choice(&default, can_merge));
        let video = video_options(&self.meta);
        let audio = audio_options(&self.meta);
        let mut children: Vec<Element> = vec![
            label().text("Format").font_size(16.).into_element(),
            format_select("Video", Side::Video, &video, choice, can_merge),
            format_select("Audio", Side::Audio, &audio, choice, can_merge),
        ];
        if !can_merge {
            let mut page = self.page;
            children.push(
                rect()
                    .horizontal()
                    .spacing(8.)
                    .cross_align(Alignment::Center)
                    .child(label().text(MERGING_HINT))
                    .child(
                        Button::new()
                            .compact()
                            .on_press(move |_| page.set(Page::Settings))
                            .child("Open Settings"),
                    )
                    .into_element(),
            );
        }
        rect()
            .vertical()
            .spacing(8.)
            .children(children)
            .into_element()
    }
}
