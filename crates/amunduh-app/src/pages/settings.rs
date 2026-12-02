use freya::prelude::*;

mod appearance_section;
mod defaults_section;
mod tool_row;

use crate::tools_state::use_tools;
use amunduh_core::tools::Tool;

/// The Settings page: Defaults, Appearance and Tools.
#[derive(PartialEq)]
pub(crate) struct SettingsPage;

impl Component for SettingsPage {
    fn render(&self) -> impl IntoElement {
        let tools = use_tools();
        let mut children: Vec<Element> = vec![
            label().text("Settings").font_size(24.).into_element(),
            defaults_section::DefaultsSection.into_element(),
            appearance_section::AppearanceSection.into_element(),
        ];
        children.push(
            rect()
                .horizontal()
                .content(Content::Flex)
                .cross_align(Alignment::Center)
                .children([
                    label()
                        .text("Tools")
                        .font_size(18.)
                        .width(Size::flex(1.))
                        .into_element(),
                    Button::new()
                        .on_press(move |_| tools.redetect())
                        .child("Re-detect")
                        .into_element(),
                ])
                .into_element(),
        );
        children.push(
            label()
                .text("Amunduh uses yt-dlp to download and ffmpeg to merge video and audio.")
                .into_element(),
        );
        for tool in Tool::ALL {
            children.push(tool_row::ToolRow { tool }.into_element());
        }
        ScrollView::new()
            .expanded()
            .spacing(16.)
            .children(children)
            .into_element()
    }
}
