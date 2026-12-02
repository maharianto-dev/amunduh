use freya::prelude::*;

mod tool_row;

use crate::tools_state::use_tools;
use amunduh_core::tools::Tool;

/// The Settings page. Only the Tools section exists so far.
#[derive(PartialEq)]
pub(crate) struct SettingsPage;

impl Component for SettingsPage {
    fn render(&self) -> impl IntoElement {
        let tools = use_tools();
        let mut children: Vec<Element> = Vec::new();
        children.push(label().text("Settings").font_size(24.).into_element());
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
        rect()
            .expanded()
            .vertical()
            .spacing(16.)
            .children(children)
            .into_element()
    }
}
