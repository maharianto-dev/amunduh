//! Video Metadata parsed from `yt-dlp -J` output.
//!
//! A Video Metadata describes one video: its identity, duration, thumbnail,
//! and the Specific Formats yt-dlp offers for it.

use serde::Deserialize;

mod fetch;
pub use fetch::{FETCH_TIMEOUT, FetchError, fetch};

/// Metadata about a video, parsed from `yt-dlp -J` output.
#[derive(Debug, Clone, PartialEq)]
pub struct VideoMetadata {
    /// The video's id (e.g. YouTube's `jNQXAC9IVRw`).
    pub id: String,
    /// The video's title.
    pub title: String,
    /// The channel that published the video, from `channel`, or `uploader` when yt-dlp omits it.
    pub channel: String,
    /// Duration in seconds, rounded; `None` for live streams.
    pub duration_secs: Option<u64>,
    /// URL of the video's thumbnail image.
    pub thumbnail_url: Option<String>,
    /// The Specific Formats yt-dlp offers, in the order it reported them.
    pub formats: Vec<SpecificFormat>,
}

/// Whether a Specific Format carries video, audio, or both.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormatKind {
    /// A video stream without audio.
    VideoOnly,
    /// An audio stream without video.
    AudioOnly,
    /// A Combined Format: video with audio.
    Combined,
}

/// A single downloadable format offered by yt-dlp.
#[derive(Debug, Clone, PartialEq)]
pub struct SpecificFormat {
    /// The format's `format_id`.
    pub id: String,
    /// Whether the format is video-only, audio-only, or combined.
    pub kind: FormatKind,
    /// File extension, e.g. `mp4`.
    pub ext: String,
    /// Video codec name, or `None` when the format has no video.
    pub vcodec: Option<String>,
    /// Audio codec name, or `None` when the format has no audio.
    pub acodec: Option<String>,
    /// Video height in pixels.
    pub height: Option<u32>,
    /// Frames per second.
    pub fps: Option<f64>,
    /// Average bitrate in kilobits per second; `None` when unknown or 0.
    pub abr: Option<f64>,
    /// File size in bytes, from `filesize` when present, else `filesize_approx`.
    pub filesize: Option<u64>,
    /// Human-readable note from yt-dlp, e.g. `240p`.
    pub note: Option<String>,
}

/// Error raised when yt-dlp's JSON output can't be read.
#[derive(Debug, thiserror::Error)]
pub enum MetadataError {
    /// The JSON didn't match the expected shape.
    #[error("couldn't read yt-dlp's video metadata: {0}")]
    Json(#[from] serde_json::Error),
    /// Neither `channel` nor `uploader` was present.
    #[error("yt-dlp's video metadata has no channel or uploader")]
    NoChannel,
}

/// Parse `yt-dlp -J` output into a VideoMetadata.
pub fn parse(json: &str) -> Result<VideoMetadata, MetadataError> {
    let raw: RawVideo = serde_json::from_str(json)?;
    // On YouTube, uploader is the channel's name; yt-dlp sometimes omits channel.
    let channel = raw
        .channel
        .or(raw.uploader)
        .ok_or(MetadataError::NoChannel)?;
    Ok(VideoMetadata {
        id: raw.id,
        title: raw.title,
        channel,
        duration_secs: raw.duration.map(|secs| secs.round() as u64),
        thumbnail_url: raw.thumbnail,
        formats: raw
            .formats
            .into_iter()
            .filter_map(RawFormat::into_specific)
            .collect(),
    })
}

/// Format a duration as `m:ss` or `h:mm:ss` (e.g. 19 -> "0:19", 3725 -> "1:02:05").
pub fn format_duration(secs: u64) -> String {
    let (hours, minutes, seconds) = (secs / 3600, (secs / 60) % 60, secs % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    }
}

/// Top-level `yt-dlp -J` fields we care about.
#[derive(Deserialize)]
struct RawVideo {
    id: String,
    title: String,
    channel: Option<String>,
    uploader: Option<String>,
    duration: Option<f64>,
    thumbnail: Option<String>,
    formats: Vec<RawFormat>,
}

/// One entry of the `formats` array.
#[derive(Deserialize)]
struct RawFormat {
    format_id: String,
    ext: String,
    vcodec: Option<String>,
    acodec: Option<String>,
    height: Option<u32>,
    fps: Option<f64>,
    abr: Option<f64>,
    filesize: Option<u64>,
    filesize_approx: Option<u64>,
    format_note: Option<String>,
}

impl RawFormat {
    fn into_specific(self) -> Option<SpecificFormat> {
        let has_video = matches!(self.vcodec.as_deref(), Some(v) if v != "none");
        let has_audio = match self.acodec.as_deref() {
            Some("none") => false,
            Some(_) => true,
            None => !has_video,
        };
        let kind = match (has_video, has_audio) {
            (true, true) => FormatKind::Combined,
            (true, false) => FormatKind::VideoOnly,
            (false, true) => FormatKind::AudioOnly,
            (false, false) => return None,
        };
        Some(SpecificFormat {
            id: self.format_id,
            kind,
            ext: self.ext,
            vcodec: codec(self.vcodec),
            acodec: codec(self.acodec),
            height: self.height,
            fps: self.fps,
            abr: self.abr.filter(|bitrate| *bitrate != 0.0),
            filesize: self.filesize.or(self.filesize_approx),
            note: self.format_note,
        })
    }
}

/// Map a codec string to `None` when absent or `"none"`.
fn codec(codec: Option<String>) -> Option<String> {
    match codec {
        Some(name) if name != "none" => Some(name),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_duration_minutes_and_seconds() {
        assert_eq!(format_duration(0), "0:00");
        assert_eq!(format_duration(19), "0:19");
        assert_eq!(format_duration(59), "0:59");
        assert_eq!(format_duration(60), "1:00");
        assert_eq!(format_duration(3725), "1:02:05");
    }

    #[test]
    fn storyboard_formats_are_skipped() {
        let json = r#"{
            "id": "abc",
            "title": "t",
            "channel": "c",
            "duration": 1.0,
            "formats": [
                {"format_id": "sb1", "ext": "m4v", "vcodec": "none", "acodec": "none", "format_note": "storyboard"},
                {"format_id": "139", "ext": "m4a", "vcodec": "none", "acodec": "mp4a.40.5"}
            ]
        }"#;
        let meta = parse(json).expect("parses");
        assert_eq!(meta.formats.len(), 1);
        assert_eq!(meta.formats[0].id, "139");
        assert_eq!(meta.formats[0].kind, FormatKind::AudioOnly);
    }

    #[test]
    fn channel_falls_back_to_uploader() {
        let json = r#"{
            "id": "abc",
            "title": "t",
            "uploader": "u",
            "duration": 1.0,
            "formats": []
        }"#;
        let meta = parse(json).expect("parses");
        assert_eq!(meta.channel, "u");
    }

    #[test]
    fn channel_prefers_channel_over_uploader() {
        let json = r#"{
            "id": "abc",
            "title": "t",
            "channel": "c",
            "uploader": "u",
            "duration": 1.0,
            "formats": []
        }"#;
        let meta = parse(json).expect("parses");
        assert_eq!(meta.channel, "c");
    }

    #[test]
    fn missing_channel_and_uploader_is_an_error() {
        let json = r#"{
            "id": "abc",
            "title": "t",
            "duration": 1.0,
            "formats": []
        }"#;
        assert!(matches!(parse(json), Err(MetadataError::NoChannel)));
    }
}
