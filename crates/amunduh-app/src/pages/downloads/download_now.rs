//! The Download now button (spec §6).

use amunduh_core::download::NewDownload;
use amunduh_core::filename_template::FilenameTemplate;
use amunduh_core::format::FormatChoice;
use amunduh_core::video_metadata::VideoMetadata;
use freya::prelude::*;

use crate::download_runner::use_download_runner;
use crate::settings_state::use_settings;
use crate::tools_state::use_tools;

/// Creates a Download from the current choices and starts it.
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
        Button::new()
            .enabled(can_download)
            .on_press(move |_| {
                // Copies, so later changes to Defaults or the form don't affect this Download.
                let new = NewDownload {
                    video_id: meta.id.clone(),
                    title: meta.title.clone(),
                    channel: meta.channel.clone(),
                    duration_secs: meta.duration_secs,
                    thumbnail_url: meta.thumbnail_url.clone(),
                    format_choice: choice.peek().clone(),
                    download_dir: download_dir.clone(),
                    filename_template: filename.peek().to_ytdlp(),
                };
                runner.download_now(new);
            })
            .child("Download now")
    }
}
