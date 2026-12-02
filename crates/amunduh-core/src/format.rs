//! Format Choice: which video and audio a Download asks yt-dlp for.
use std::str::FromStr;

use crate::parse::UnknownVariant;

/// A generic, human-facing format request that maps to a well-known yt-dlp selector.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GenericFormat {
    /// The best available video stream.
    BestVideo,
    /// The best available audio stream.
    BestAudio,
}

impl GenericFormat {
    /// Stable text form used in `Selection` storage: `"best_video"` or `"best_audio"`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::BestVideo => "best_video",
            Self::BestAudio => "best_audio",
        }
    }
}

impl FromStr for GenericFormat {
    type Err = UnknownVariant;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "best_video" => Ok(Self::BestVideo),
            "best_audio" => Ok(Self::BestAudio),
            _ => Err(UnknownVariant {
                kind: "generic format",
                value: s.to_string(),
            }),
        }
    }
}

/// One side of a Format Choice: either a generic request or an explicit yt-dlp format ID.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Selection {
    /// A well-known selector such as best video or best audio.
    Generic(GenericFormat),
    /// An exact yt-dlp format ID chosen by the user.
    Specific(String),
}

impl Selection {
    /// Stable text form for storage: `generic:<name>` or `specific:<format id>`.
    pub fn to_text(&self) -> String {
        match self {
            Self::Generic(g) => format!("generic:{}", g.as_str()),
            Self::Specific(id) => format!("specific:{id}"),
        }
    }
}

impl FromStr for Selection {
    type Err = UnknownVariant;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.split_once(':') {
            Some(("generic", name)) => Ok(Self::Generic(name.parse()?)),
            Some(("specific", id)) => Ok(Self::Specific(id.to_string())),
            _ => Err(UnknownVariant {
                kind: "format selection",
                value: s.to_string(),
            }),
        }
    }
}

/// The pair of video and audio selections for a Download; at least one side is set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormatChoice {
    video: Option<Selection>,
    audio: Option<Selection>,
}

impl FormatChoice {
    /// Build a choice from its two sides; rejects when both are `None`.
    pub fn new(
        video: Option<Selection>,
        audio: Option<Selection>,
    ) -> Result<Self, EmptyFormatChoice> {
        if video.is_none() && audio.is_none() {
            return Err(EmptyFormatChoice);
        }
        Ok(Self { video, audio })
    }

    /// The default choice: best video plus best audio.
    pub fn best_video_and_audio() -> Self {
        Self {
            video: Some(Selection::Generic(GenericFormat::BestVideo)),
            audio: Some(Selection::Generic(GenericFormat::BestAudio)),
        }
    }

    /// The requested video selection, if any.
    pub fn video(&self) -> Option<&Selection> {
        self.video.as_ref()
    }

    /// The requested audio selection, if any.
    pub fn audio(&self) -> Option<&Selection> {
        self.audio.as_ref()
    }
}

/// Returned when a Format Choice is built with neither video nor audio.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("a Format Choice needs a video or an audio selection")]
pub struct EmptyFormatChoice;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selection_text_round_trips() {
        for sel in [
            Selection::Generic(GenericFormat::BestVideo),
            Selection::Generic(GenericFormat::BestAudio),
            Selection::Specific("137".to_string()),
        ] {
            assert_eq!(sel.to_text().parse::<Selection>().unwrap(), sel);
        }
    }

    #[test]
    fn bad_selection_text_is_an_error() {
        assert!("bogus".parse::<Selection>().is_err());
        assert!("generic:nope".parse::<Selection>().is_err());
    }

    #[test]
    fn empty_format_choice_is_rejected() {
        assert_eq!(FormatChoice::new(None, None), Err(EmptyFormatChoice));
    }

    #[test]
    fn one_side_is_enough() {
        let c =
            FormatChoice::new(None, Some(Selection::Generic(GenericFormat::BestAudio))).unwrap();
        assert!(c.video().is_none());
        assert_eq!(
            c.audio(),
            Some(&Selection::Generic(GenericFormat::BestAudio))
        );
    }
}
