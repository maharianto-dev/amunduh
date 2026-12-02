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
    /// The best single file that already has both video and audio (no Merging needed).
    BestCombined,
}

impl GenericFormat {
    /// Stable text form used in `Selection` storage: `"best_video"` or `"best_audio"`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::BestVideo => "best_video",
            Self::BestAudio => "best_audio",
            Self::BestCombined => "best_combined",
        }
    }

    /// The yt-dlp `-f` selector: `bv`, `ba` or `b`.
    pub fn selector(self) -> &'static str {
        match self {
            Self::BestVideo => "bv",
            Self::BestAudio => "ba",
            Self::BestCombined => "b",
        }
    }

    /// The name shown to the user: `Best video`, `Best audio` or `Best combined`.
    pub fn label(self) -> &'static str {
        match self {
            Self::BestVideo => "Best video",
            Self::BestAudio => "Best audio",
            Self::BestCombined => "Best combined",
        }
    }
}

impl FromStr for GenericFormat {
    type Err = UnknownVariant;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "best_video" => Ok(Self::BestVideo),
            "best_audio" => Ok(Self::BestAudio),
            "best_combined" => Ok(Self::BestCombined),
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

    /// The yt-dlp `-f` selector for this side alone.
    pub fn selector(&self) -> &str {
        match self {
            Self::Generic(g) => g.selector(),
            Self::Specific(id) => id,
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

    /// The yt-dlp `-f` selector: `video+audio` when both sides are set, else the one set side.
    pub fn selector(&self) -> String {
        match (&self.video, &self.audio) {
            (Some(v), Some(a)) => format!("{}+{}", v.selector(), a.selector()),
            (Some(v), None) => v.selector().to_string(),
            (None, Some(a)) => a.selector().to_string(),
            (None, None) => unreachable!("FormatChoice::new rejects an empty choice"),
        }
    }

    /// Whether yt-dlp must merge a separate video and audio stream (needs ffmpeg).
    pub fn needs_merging(&self) -> bool {
        self.video.is_some() && self.audio.is_some()
    }

    /// The Format Choice in words for the Queue, e.g. `Video: Best video · Audio: None`.
    pub fn summary(&self) -> String {
        format!(
            "Video: {} · Audio: {}",
            side_label(self.video.as_ref()),
            side_label(self.audio.as_ref())
        )
    }
}

/// One side of a Format Choice in words; Specific Formats show their yt-dlp format ID.
fn side_label(selection: Option<&Selection>) -> String {
    match selection {
        None => "None".to_string(),
        Some(Selection::Generic(generic)) => generic.label().to_string(),
        Some(Selection::Specific(id)) => format!("Format {id}"),
    }
}

/// Returned when a Format Choice is built with neither video nor audio.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("a Format Choice needs a video or an audio selection")]
pub struct EmptyFormatChoice;

#[cfg(test)]
mod tests {
    use super::*;

    fn generic(g: GenericFormat) -> Option<Selection> {
        Some(Selection::Generic(g))
    }

    fn specific(id: &str) -> Option<Selection> {
        Some(Selection::Specific(id.to_string()))
    }

    #[test]
    fn selection_text_round_trips() {
        for sel in [
            Selection::Generic(GenericFormat::BestVideo),
            Selection::Generic(GenericFormat::BestAudio),
            Selection::Generic(GenericFormat::BestCombined),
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

    #[test]
    fn selector_best_video_and_audio() {
        assert_eq!(FormatChoice::best_video_and_audio().selector(), "bv+ba");
    }

    #[test]
    fn selector_best_combined() {
        let c = FormatChoice::new(generic(GenericFormat::BestCombined), None).unwrap();
        assert_eq!(c.selector(), "b");
    }

    #[test]
    fn selector_audio_only() {
        let c = FormatChoice::new(None, generic(GenericFormat::BestAudio)).unwrap();
        assert_eq!(c.selector(), "ba");
    }

    #[test]
    fn selector_specific_ids() {
        let c = FormatChoice::new(specific("137"), specific("251")).unwrap();
        assert_eq!(c.selector(), "137+251");
    }

    #[test]
    fn selector_combined_specific() {
        let c = FormatChoice::new(specific("18"), None).unwrap();
        assert_eq!(c.selector(), "18");
    }

    #[test]
    fn needs_merging_only_with_both_sides() {
        assert!(FormatChoice::best_video_and_audio().needs_merging());
        assert!(
            !FormatChoice::new(specific("18"), None)
                .unwrap()
                .needs_merging()
        );
        assert!(
            !FormatChoice::new(None, generic(GenericFormat::BestAudio))
                .unwrap()
                .needs_merging()
        );
    }

    #[test]
    fn summary_names_both_sides() {
        assert_eq!(
            FormatChoice::best_video_and_audio().summary(),
            "Video: Best video · Audio: Best audio"
        );
    }

    #[test]
    fn summary_shows_none_and_format_ids() {
        let choice = FormatChoice::new(Some(Selection::Specific("137".into())), None).unwrap();
        assert_eq!(choice.summary(), "Video: Format 137 · Audio: None");
        let combined =
            FormatChoice::new(Some(Selection::Generic(GenericFormat::BestCombined)), None).unwrap();
        assert_eq!(combined.summary(), "Video: Best combined · Audio: None");
    }
}
