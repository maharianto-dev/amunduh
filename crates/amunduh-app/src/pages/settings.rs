use freya::prelude::*;

mod appearance_section;
mod defaults_section;
mod tool_row;

use crate::tools_state::use_tools;
use crate::ui;
use amunduh_core::tools::Tool;

/// The Settings page: Defaults, Appearance and Tools.
#[derive(PartialEq)]
pub(crate) struct SettingsPage;

impl Component for SettingsPage {
    fn render(&self) -> impl IntoElement {
        let tools = use_tools();
        let colors = use_theme().read().colors.clone();

        let mut tool_children: Vec<Element> = vec![
            rect()
                .horizontal()
                .content(Content::Flex)
                .cross_align(Alignment::Center)
                .children([
                    rect()
                        .width(Size::flex(1.))
                        .child(ui::section_heading(&colors, "Tools"))
                        .into_element(),
                    Button::new()
                        .on_press(move |_| tools.redetect())
                        .child("Re-detect")
                        .into_element(),
                ])
                .into_element(),
            ui::muted(
                &colors,
                "Amunduh uses yt-dlp to download and ffmpeg to merge video and audio.",
            ),
        ];
        for tool in Tool::ALL {
            tool_children.push(tool_row::ToolRow { tool }.into_element());
        }

        let children: Vec<Element> = vec![
            ui::page_title(&colors, "Settings"),
            defaults_section::DefaultsSection.into_element(),
            appearance_section::AppearanceSection.into_element(),
            ui::card(&colors).children(tool_children).into_element(),
        ];
        ScrollView::new()
            .expanded()
            .child(
                rect()
                    .width(Size::fill())
                    .padding((0., 16., 24., 0.))
                    .spacing(ui::PAGE_GAP)
                    .children(children)
                    .into_element(),
            )
            .into_element()
    }
}
