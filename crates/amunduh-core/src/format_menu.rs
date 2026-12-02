//! The options listed in the Format Choice dropdowns (spec §4).
use std::cmp::Reverse;

use crate::format::{GenericFormat, Selection};
use crate::video_metadata::{FormatKind, SpecificFormat, VideoMetadata};

mod label;
mod picker;
pub use picker::{Side, initial_choice, is_enabled, pick};

/// One entry in the Video or Audio dropdown.
#[derive(Debug, Clone, PartialEq)]
pub struct FormatOption {
    /// What picking this entry selects; `None` is the "None" entry.
    pub selection: Option<Selection>,
    /// The text shown in the dropdown.
    pub label: String,
    /// Whether this entry already carries audio (a Combined Format or Best combined).
    pub combined: bool,
}

impl FormatOption {
    fn generic(format: GenericFormat, label: &str, combined: bool) -> Self {
        Self {
            selection: Some(Selection::Generic(format)),
            label: label.to_string(),
            combined,
        }
    }

    fn none() -> Self {
        Self {
            selection: None,
            label: "None".to_string(),
            combined: false,
        }
    }

    fn specific(f: &SpecificFormat, label: String) -> Self {
        Self {
            selection: Some(Selection::Specific(f.id.clone())),
            label,
            combined: f.kind == FormatKind::Combined,
        }
    }
}

/// Video dropdown: Best video, Best combined, None, then video-only and Combined Formats, tallest first.
pub fn video_options(meta: &VideoMetadata) -> Vec<FormatOption> {
    let mut formats: Vec<&SpecificFormat> = meta
        .formats
        .iter()
        .filter(|f| matches!(f.kind, FormatKind::VideoOnly | FormatKind::Combined))
        .collect();
    formats.sort_by_key(|f| Reverse(f.height));
    let mut options = vec![
        FormatOption::generic(GenericFormat::BestVideo, "Best video", false),
        FormatOption::generic(GenericFormat::BestCombined, "Best combined", true),
        FormatOption::none(),
    ];
    options.extend(
        formats
            .into_iter()
            .map(|f| FormatOption::specific(f, label::video_label(f))),
    );
    options
}

/// Audio dropdown: Best audio, None, then audio-only formats, highest bitrate first.
pub fn audio_options(meta: &VideoMetadata) -> Vec<FormatOption> {
    let mut formats: Vec<&SpecificFormat> = meta
        .formats
        .iter()
        .filter(|f| f.kind == FormatKind::AudioOnly)
        .collect();
    // Unknown bitrate sorts last.
    formats.sort_by(|a, b| b.abr.unwrap_or(-1.0).total_cmp(&a.abr.unwrap_or(-1.0)));
    let mut options = vec![
        FormatOption::generic(GenericFormat::BestAudio, "Best audio", false),
        FormatOption::none(),
    ];
    options.extend(
        formats
            .into_iter()
            .map(|f| FormatOption::specific(f, label::audio_label(f))),
    );
    options
}
