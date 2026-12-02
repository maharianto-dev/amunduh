//! The Format Choice rules applied when the user picks a dropdown entry (spec §4).
use super::FormatOption;
use crate::format::{FormatChoice, GenericFormat, Selection};

/// Which dropdown an entry belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    /// The Video dropdown.
    Video,
    /// The Audio dropdown.
    Audio,
}

/// The Format Choice after picking `option` on `side`, or `None` when both sides would be empty.
/// A video entry that already carries audio clears the audio side.
pub fn pick(current: &FormatChoice, side: Side, option: &FormatOption) -> Option<FormatChoice> {
    let (video, audio) = match side {
        Side::Video if option.combined => (option.selection.clone(), None),
        Side::Video => (option.selection.clone(), current.audio().cloned()),
        Side::Audio => (current.video().cloned(), option.selection.clone()),
    };
    // The only error is "both sides empty", which means this entry can't be picked.
    FormatChoice::new(video, audio).ok()
}

/// Whether `option` can be picked: the result is valid and needs no Merging unless ffmpeg is ready.
pub fn is_enabled(
    current: &FormatChoice,
    side: Side,
    option: &FormatOption,
    can_merge: bool,
) -> bool {
    pick(current, side, option).is_some_and(|choice| can_merge || !choice.needs_merging())
}

/// The choice the dropdowns start from: the Default Format Choice, or Best combined alone
/// when the default needs Merging and ffmpeg is missing.
pub fn initial_choice(default: &FormatChoice, can_merge: bool) -> FormatChoice {
    if can_merge || !default.needs_merging() {
        return default.clone();
    }
    FormatChoice::new(Some(Selection::Generic(GenericFormat::BestCombined)), None)
        .expect("the video side is set")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn generic(g: GenericFormat) -> Option<Selection> {
        Some(Selection::Generic(g))
    }
    fn specific(id: &str) -> Option<Selection> {
        Some(Selection::Specific(id.to_string()))
    }
    fn option(selection: Option<Selection>, combined: bool) -> FormatOption {
        FormatOption {
            selection,
            label: "x".to_string(),
            combined,
        }
    }
    fn choice(video: Option<Selection>, audio: Option<Selection>) -> FormatChoice {
        FormatChoice::new(video, audio).unwrap()
    }

    #[test]
    fn combined_video_clears_audio() {
        let current = FormatChoice::best_video_and_audio();
        let result = pick(&current, Side::Video, &option(specific("18"), true));
        assert_eq!(result, Some(choice(specific("18"), None)));
    }

    #[test]
    fn best_combined_clears_audio() {
        let current = FormatChoice::best_video_and_audio();
        let result = pick(
            &current,
            Side::Video,
            &option(generic(GenericFormat::BestCombined), true),
        );
        assert_eq!(
            result,
            Some(choice(generic(GenericFormat::BestCombined), None))
        );
    }

    #[test]
    fn video_only_pick_keeps_audio() {
        let current = FormatChoice::best_video_and_audio();
        let result = pick(&current, Side::Video, &option(specific("134"), false));
        assert_eq!(
            result,
            Some(choice(specific("134"), generic(GenericFormat::BestAudio)))
        );
    }

    #[test]
    fn both_none_is_rejected() {
        let current = choice(None, generic(GenericFormat::BestAudio));
        let result = pick(&current, Side::Audio, &option(None, false));
        assert_eq!(result, None);
        assert!(!is_enabled(
            &current,
            Side::Audio,
            &option(None, false),
            true
        ));
    }

    #[test]
    fn merging_choice_needs_ffmpeg() {
        let current = choice(generic(GenericFormat::BestCombined), None);
        let audio = option(generic(GenericFormat::BestAudio), false);
        assert!(!is_enabled(&current, Side::Audio, &audio, false));
        assert!(is_enabled(&current, Side::Audio, &audio, true));

        let current2 = choice(None, generic(GenericFormat::BestAudio));
        let video = option(generic(GenericFormat::BestVideo), false);
        assert!(!is_enabled(&current2, Side::Video, &video, false));
    }

    #[test]
    fn non_merging_choice_works_without_ffmpeg() {
        let current = choice(generic(GenericFormat::BestCombined), None);
        let video = option(specific("18"), true);
        assert!(is_enabled(&current, Side::Video, &video, false));
    }

    #[test]
    fn initial_choice_without_ffmpeg_is_best_combined() {
        let best = FormatChoice::best_video_and_audio();
        assert_eq!(
            initial_choice(&best, false),
            choice(generic(GenericFormat::BestCombined), None)
        );
        assert_eq!(initial_choice(&best, true), best);
        let audio_only = choice(None, generic(GenericFormat::BestAudio));
        assert_eq!(initial_choice(&audio_only, false), audio_only);
    }
}
