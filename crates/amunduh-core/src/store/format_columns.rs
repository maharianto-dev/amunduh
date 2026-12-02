//! Storage form of a Format Choice: two nullable text columns.
use super::StoreError;
use crate::format::{FormatChoice, Selection};

/// The `format_video` and `format_audio` column values.
pub(crate) fn format_to_columns(choice: &FormatChoice) -> (Option<String>, Option<String>) {
    (
        choice.video().map(Selection::to_text),
        choice.audio().map(Selection::to_text),
    )
}

/// Rebuild a Format Choice from its two columns.
pub(crate) fn format_from_columns(
    video: Option<String>,
    audio: Option<String>,
) -> Result<FormatChoice, StoreError> {
    let video = video.map(|s| s.parse::<Selection>()).transpose()?;
    let audio = audio.map(|s| s.parse::<Selection>()).transpose()?;
    Ok(FormatChoice::new(video, audio)?)
}
