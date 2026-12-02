//! The Download now and Add to Queue buttons (spec §6, §7).

use amunduh_core::download::NewDownload;
use amunduh_core::filename_template::FilenameTemplate;
use amunduh_core::format::FormatChoice;
use amunduh_core::video_metadata::VideoMetadata;
use freya::prelude::*;

use crate::download_runner::use_download_runner;
use crate::settings_state::use_settings;
use crate::tools_state::use_tools;

/// Creates a Download from the current choices; starts it, or only queues it.
#[derive(PartialEq)]
pub(crate) struct DownloadNow {
    pub(crate) meta: VideoMetadata,
    pub(crate) choice: State<FormatChoice>,
    pub(crate) filename: State<FilenameTemplate>,
}

impl Component for DownloadNow {
    fn render(&self) -> impl IntoElement {
        let runner = use_download_runner();
        let can_download = use_tools().can_download();
        let download_dir = use_settings().current().download_dir;
        let meta = self.meta.clone();
        let choice = self.choice;
        let filename = self.filename;
        // Copies, so later changes to Defaults or the form don't affect this Download.
        let build = move || NewDownload {
            video_id: meta.id.clone(),
            title: meta.title.clone(),
            channel: meta.channel.clone(),
            duration_secs: meta.duration_secs,
            thumbnail_url: meta.thumbnail_url.clone(),
            format_choice: choice.peek().clone(),
            download_dir: download_dir.clone(),
            filename_template: filename.peek().to_ytdlp(),
        };
        let build_queued = build.clone();
        rect()
            .horizontal()
            .spacing(8.)
            .child(
                Button::new()
                    .enabled(can_download)
                    .on_press(move |_| runner.download_now(build()))
                    .child("Download now"),
            )
            .child(
                Button::new()
                    .enabled(can_download)
                    .on_press(move |_| runner.add_to_queue(build_queued()))
                    .child("Add to Queue"),
            )
    }
}
