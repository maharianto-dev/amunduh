//! Integration test: dropdown options built from a recorded `yt-dlp -J` fixture.

use amunduh_core::format::{GenericFormat, Selection};
use amunduh_core::format_menu::{FormatOption, audio_options, video_options};
use amunduh_core::video_metadata::parse;

const FIXTURE: &str = include_str!("fixtures/ytdlp-J-jNQXAC9IVRw.json");

fn labels(options: &[FormatOption]) -> Vec<&str> {
    options.iter().map(|o| o.label.as_str()).collect()
}

#[test]
fn video_options_list_generic_none_then_tallest_first() {
    let options = video_options(&parse(FIXTURE).unwrap());
    assert_eq!(
        labels(&options),
        [
            "Best video",
            "Best combined",
            "None",
            "240p · avc1 · 0.3 MB",
            "240p · avc1 + mp4a · 0.6 MB",
            "240p · av01 · 0.2 MB",
            "144p · avc1 · 0.2 MB",
        ]
    );
    assert_eq!(
        options[0].selection,
        Some(Selection::Generic(GenericFormat::BestVideo))
    );
    assert_eq!(options[2].selection, None);
    assert_eq!(
        options[4].selection,
        Some(Selection::Specific("18".to_string()))
    );
    let combined: Vec<bool> = options.iter().map(|o| o.combined).collect();
    assert_eq!(combined, [false, true, false, false, true, false, false]);
}

#[test]
fn audio_options_list_generic_none_then_highest_bitrate_first() {
    let options = audio_options(&parse(FIXTURE).unwrap());
    assert_eq!(
        labels(&options),
        [
            "Best audio",
            "None",
            "mp4a · 130k · 0.3 MB",
            "opus · 106k · 0.3 MB",
            "mp4a · 49k · 0.1 MB",
            "mp4",
        ]
    );
    assert_eq!(
        options[3].selection,
        Some(Selection::Specific("251".to_string()))
    );
    assert!(options.iter().all(|o| !o.combined));
}
