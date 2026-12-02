//! Which Stage a running Download is in.

use crate::download_run::parse::OutputLine;
use crate::format::FormatChoice;

/// One phase of a running Download.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    /// Downloading the video stream (or a Combined Format).
    DownloadingVideo,
    /// Downloading the audio stream.
    DownloadingAudio,
    /// ffmpeg is joining video and audio.
    Merging,
}

impl Stage {
    /// Text shown to the user.
    pub fn label(self) -> &'static str {
        match self {
            Self::DownloadingVideo => "Downloading Video",
            Self::DownloadingAudio => "Downloading Audio",
            Self::Merging => "Merging",
        }
    }
}

/// Turns Destination/Merger lines into Stage changes.
/// yt-dlp downloads video first, then audio, so the first Destination is the video
/// when the Format Choice has a video side, and every later one is audio.
#[derive(Debug, Clone)]
pub struct StageTracker {
    has_video: bool,
    destinations: u32,
}

impl StageTracker {
    /// A tracker for a Download with this Format Choice.
    pub fn new(choice: &FormatChoice) -> Self {
        Self {
            has_video: choice.video().is_some(),
            destinations: 0,
        }
    }

    /// The Stage that starts with this line, if any.
    pub fn on_line(&mut self, line: &OutputLine) -> Option<Stage> {
        match line {
            OutputLine::Destination(_) => {
                let first = self.destinations == 0;
                self.destinations += 1;
                Some(if first && self.has_video {
                    Stage::DownloadingVideo
                } else {
                    Stage::DownloadingAudio
                })
            }
            OutputLine::Merging => Some(Stage::Merging),
            _ => None,
        }
    }
}
