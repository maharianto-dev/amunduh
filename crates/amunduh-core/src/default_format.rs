//! The Default Format Choice options offered in Settings (Generic Formats only).
use crate::format::{FormatChoice, GenericFormat, Selection};

/// One of the Generic-only Format Choices a user can pick as the default.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DefaultFormat {
    /// Best video plus best audio.
    VideoAndAudio,
    /// Best video only.
    VideoOnly,
    /// Best audio only.
    AudioOnly,
}

impl DefaultFormat {
    /// All options, in the order Settings shows them.
    pub const ALL: [Self; 3] = [Self::VideoAndAudio, Self::VideoOnly, Self::AudioOnly];

    /// Text shown to the user: "Best video + best audio", "Best video only", "Best audio only".
    pub fn label(self) -> &'static str {
        match self {
            Self::VideoAndAudio => "Best video + best audio",
            Self::VideoOnly => "Best video only",
            Self::AudioOnly => "Best audio only",
        }
    }

    /// The Format Choice this option stands for.
    pub fn to_choice(self) -> FormatChoice {
        let video = match self {
            Self::VideoAndAudio | Self::VideoOnly => {
                Some(Selection::Generic(GenericFormat::BestVideo))
            }
            Self::AudioOnly => None,
        };
        let audio = match self {
            Self::VideoAndAudio | Self::AudioOnly => {
                Some(Selection::Generic(GenericFormat::BestAudio))
            }
            Self::VideoOnly => None,
        };
        FormatChoice::new(video, audio).expect("a DefaultFormat always has a video or audio side")
    }

    /// The option matching `choice`, or None if it is not one of the three Generic-only choices
    /// (e.g. it has a Specific Format).
    pub fn from_choice(choice: &FormatChoice) -> Option<Self> {
        match (choice.video(), choice.audio()) {
            (
                Some(Selection::Generic(GenericFormat::BestVideo)),
                Some(Selection::Generic(GenericFormat::BestAudio)),
            ) => Some(Self::VideoAndAudio),
            (Some(Selection::Generic(GenericFormat::BestVideo)), None) => Some(Self::VideoOnly),
            (None, Some(Selection::Generic(GenericFormat::BestAudio))) => Some(Self::AudioOnly),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_round_trip_through_choice() {
        for variant in DefaultFormat::ALL {
            assert_eq!(
                DefaultFormat::from_choice(&variant.to_choice()),
                Some(variant)
            );
        }
    }

    #[test]
    fn video_and_audio_matches_default_choice() {
        assert_eq!(
            DefaultFormat::VideoAndAudio.to_choice(),
            FormatChoice::best_video_and_audio()
        );
    }

    #[test]
    fn specific_format_is_not_a_default() {
        let choice = FormatChoice::new(Some(Selection::Specific("137".into())), None).unwrap();
        assert_eq!(DefaultFormat::from_choice(&choice), None);
    }

    #[test]
    fn labels_are_exact() {
        assert_eq!(
            DefaultFormat::VideoAndAudio.label(),
            "Best video + best audio"
        );
        assert_eq!(DefaultFormat::VideoOnly.label(), "Best video only");
        assert_eq!(DefaultFormat::AudioOnly.label(), "Best audio only");
    }
}
