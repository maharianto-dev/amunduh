use amunduh_core::filename_template::PreviewData;
use freya::prelude::*;

mod done_row;
mod done_tab;
mod download_now;
mod finished_time;
mod format_choice_form;
mod format_select;
mod list_tabs;
mod metadata_card;
mod queue_row;
mod queue_tab;
mod run_panel;
mod speed_graph;
mod speed_readout;
mod thumbnail;
mod tool_banner;
mod video_entry;
mod video_fetch;

use crate::page::Page;
use crate::settings_state::use_settings;
use crate::template_builder::TemplateBuilder;
use crate::tools_state::use_tools;

/// The Downloads page; Tool banners on top (spec §2), then the per-Download controls.
#[derive(PartialEq)]
pub(crate) struct DownloadsPage {
    pub(crate) page: State<Page>,
}

impl Component for DownloadsPage {
    fn render(&self) -> impl IntoElement {
        let tools = use_tools();
        let defaults = use_settings().current().filename_template;
        // The per-Download Override; Download now copies it.
        let mut filename_override = use_state(|| defaults.clone());
        let fetch = video_fetch::use_video_fetch();
        let mut children: Vec<Element> = Vec::new();
        if !tools.can_download() {
            children.push(tool_banner::tool_banner(
                tool_banner::BannerKind::Blocking,
                tool_banner::YTDLP_MISSING,
                "Set up yt-dlp",
                self.page,
            ));
        }
        if !tools.can_merge() {
            children.push(tool_banner::tool_banner(
                tool_banner::BannerKind::Warning,
                tool_banner::FFMPEG_MISSING,
                "Set up ffmpeg",
                self.page,
            ));
        }
        children.push(label().text("Downloads").font_size(24.).into_element());
        children.push(
            video_entry::VideoEntry {
                page: self.page,
                fetch,
            }
            .into_element(),
        );
        children.push(label().text("Filename").font_size(16.).into_element());
        children.push(
            TemplateBuilder {
                initial: filename_override.peek().clone(),
                preview: PreviewData::sample(),
                on_change: EventHandler::new(move |template| filename_override.set(template)),
            }
            .into_element(),
        );
        if let video_fetch::FetchState::Loaded(meta) = fetch.current() {
            // Keyed by video id so each Video gets a fresh button.
            let key = meta.id.clone();
            children.push(
                rect()
                    .key(key)
                    .child(download_now::DownloadNow {
                        meta,
                        choice: fetch.choice(),
                        filename: filename_override,
                    })
                    .into_element(),
            );
        }
        children.push(run_panel::RunPanel.into_element());
        children.push(list_tabs::ListTabs.into_element());
        // Scrolls: with the Queue the page is taller than the smallest window (960×640).
        ScrollView::new()
            .expanded()
            .spacing(8.)
            .children(children)
            .into_element()
    }
}
