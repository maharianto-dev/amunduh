//! Human-readable labels for Specific Formats in the Format Choice dropdowns.
use crate::video_metadata::{FormatKind, SpecificFormat};

const SEPARATOR: &str = " · ";

/// Label for a video-only or Combined Format, e.g. `1080p60 · vp9 · 142 MB`.
pub(crate) fn video_label(f: &SpecificFormat) -> String {
    let mut parts: Vec<String> = Vec::new();
    if let Some(h) = f.height {
        match f.fps {
            Some(fps) if fps > 30.0 => parts.push(format!("{h}p{}", fps.round() as u32)),
            _ => parts.push(format!("{h}p")),
        }
    }
    let video_codec = f.vcodec.as_deref().map_or(f.ext.as_str(), short_codec);
    match (f.kind, f.acodec.as_deref()) {
        (FormatKind::Combined, Some(a)) => {
            parts.push(format!("{video_codec} + {}", short_codec(a)))
        }
        _ => parts.push(video_codec.to_string()),
    }
    if let Some(bytes) = f.filesize {
        parts.push(size_label(bytes));
    }
    parts.join(SEPARATOR)
}

/// Label for an audio-only format, e.g. `opus · 160k · 5.0 MB`.
pub(crate) fn audio_label(f: &SpecificFormat) -> String {
    let mut parts: Vec<String> = Vec::new();
    parts.push(
        f.acodec
            .as_deref()
            .map_or(f.ext.as_str(), short_codec)
            .to_string(),
    );
    if let Some(abr) = f.abr {
        parts.push(format!("{}k", abr.round() as u64));
    }
    if let Some(bytes) = f.filesize {
        parts.push(size_label(bytes));
    }
    parts.join(SEPARATOR)
}

/// The codec family: the text before the first `.`.
fn short_codec(codec: &str) -> &str {
    codec.split('.').next().unwrap_or(codec)
}

/// Size in decimal megabytes: one decimal under 10 MB, none above.
fn size_label(bytes: u64) -> String {
    let mb = bytes as f64 / 1_000_000.0;
    let tenths = (mb * 10.0).round() / 10.0;
    if tenths < 10.0 {
        format!("{tenths:.1} MB")
    } else {
        format!("{mb:.0} MB")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn video_label_high_fps() {
        let f = SpecificFormat {
            id: "x".to_string(),
            kind: FormatKind::VideoOnly,
            ext: "webm".to_string(),
            vcodec: Some("vp9".to_string()),
            acodec: None,
            height: Some(1080),
            fps: Some(60.0),
            abr: None,
            filesize: Some(142_000_000),
            note: None,
        };
        assert_eq!(video_label(&f), "1080p60 · vp9 · 142 MB");
    }

    #[test]
    fn video_label_hides_fps_up_to_30() {
        let f = SpecificFormat {
            id: "x".to_string(),
            kind: FormatKind::VideoOnly,
            ext: "mp4".to_string(),
            vcodec: Some("avc1.4D400B".to_string()),
            acodec: None,
            height: Some(144),
            fps: Some(15.0),
            abr: None,
            filesize: Some(195_278),
            note: None,
        };
        assert_eq!(video_label(&f), "144p · avc1 · 0.2 MB");
    }

    #[test]
    fn combined_label_shows_both_codecs() {
        let f = SpecificFormat {
            id: "x".to_string(),
            kind: FormatKind::Combined,
            ext: "mp4".to_string(),
            vcodec: Some("avc1.42001E".to_string()),
            acodec: Some("mp4a.40.2".to_string()),
            height: Some(240),
            fps: Some(15.0),
            abr: None,
            filesize: Some(635_110),
            note: None,
        };
        assert_eq!(video_label(&f), "240p · avc1 + mp4a · 0.6 MB");
    }

    #[test]
    fn audio_label_with_bitrate_and_size() {
        let f = SpecificFormat {
            id: "x".to_string(),
            kind: FormatKind::AudioOnly,
            ext: "webm".to_string(),
            vcodec: None,
            acodec: Some("opus".to_string()),
            height: None,
            fps: None,
            abr: Some(160.0),
            filesize: Some(5_000_000),
            note: None,
        };
        assert_eq!(audio_label(&f), "opus · 160k · 5.0 MB");
    }

    #[test]
    fn audio_label_without_data_falls_back_to_ext() {
        let f = SpecificFormat {
            id: "x".to_string(),
            kind: FormatKind::AudioOnly,
            ext: "mp4".to_string(),
            vcodec: None,
            acodec: None,
            height: None,
            fps: None,
            abr: None,
            filesize: None,
            note: None,
        };
        assert_eq!(audio_label(&f), "mp4");
    }

    #[test]
    fn size_just_under_ten_mb_has_no_decimal() {
        assert_eq!(size_label(9_960_000), "10 MB");
        assert_eq!(size_label(9_940_000), "9.9 MB");
    }
}
