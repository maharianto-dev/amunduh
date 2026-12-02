//! Parsing recorded yt-dlp download output and tracking Stages.

use std::path::{Path, PathBuf};

use amunduh_core::download_run::parse::{OutputLine, parse_line};
use amunduh_core::download_run::stage::{Stage, StageTracker};
use amunduh_core::format::{FormatChoice, GenericFormat, Selection};

/// Parses the whole fixture text, feeding every line to a `StageTracker`.
fn run(fixture: &str, choice: &FormatChoice) -> (Vec<Stage>, Option<PathBuf>, bool, usize) {
    let mut tracker = StageTracker::new(choice);
    let mut stages = Vec::new();
    let mut path = None;
    let mut already = false;
    let mut progress_count = 0;
    for line in fixture.lines() {
        let output = parse_line(line).expect("line parses");
        if let Some(stage) = tracker.on_line(&output) {
            stages.push(stage);
        }
        match output {
            OutputLine::Progress(_) => progress_count += 1,
            OutputLine::FilePath(p) => path = Some(p),
            OutputLine::AlreadyDownloaded => already = true,
            _ => {}
        }
    }
    (stages, path, already, progress_count)
}

#[test]
fn merge_has_video_audio_merging_stages() {
    let fixture = include_str!("fixtures/download/merge.stdout.txt");
    let (stages, path, already, progress_count) =
        run(fixture, &FormatChoice::best_video_and_audio());
    assert_eq!(
        stages,
        vec![
            Stage::DownloadingVideo,
            Stage::DownloadingAudio,
            Stage::Merging
        ]
    );
    assert_eq!(
        path.as_deref(),
        Some(Path::new("/downloads/Me at the zoo [jNQXAC9IVRw].webm"))
    );
    assert_eq!(progress_count, 18);
    assert!(!already);
}

#[test]
fn combined_has_one_stage() {
    let fixture = include_str!("fixtures/download/combined.stdout.txt");
    let choice = FormatChoice::new(Some(Selection::Generic(GenericFormat::BestCombined)), None)
        .expect("choice is valid");
    let (stages, path, already, progress_count) = run(fixture, &choice);
    assert_eq!(stages, vec![Stage::DownloadingVideo]);
    assert!(path.unwrap().to_string_lossy().ends_with(".mp4"));
    assert!(!already);
    assert!(progress_count > 0);
}

#[test]
fn already_downloaded_reports_path() {
    let fixture = include_str!("fixtures/download/already.stdout.txt");
    let (stages, path, already, progress_count) =
        run(fixture, &FormatChoice::best_video_and_audio());
    assert!(already);
    assert!(stages.is_empty());
    assert!(path.unwrap().to_string_lossy().ends_with(".webm"));
    assert_eq!(progress_count, 0);
}

#[test]
fn error_has_no_path() {
    let fixture = include_str!("fixtures/download/error.stdout.txt");
    let (stages, path, already, progress_count) =
        run(fixture, &FormatChoice::best_video_and_audio());
    assert!(path.is_none());
    assert!(stages.is_empty());
    assert!(!already);
    assert_eq!(progress_count, 0);
}

#[test]
fn audio_only_first_destination_is_audio() {
    let fixture = include_str!("fixtures/download/combined.stdout.txt");
    let choice = FormatChoice::new(None, Some(Selection::Generic(GenericFormat::BestAudio)))
        .expect("choice is valid");
    let (stages, ..) = run(fixture, &choice);
    assert_eq!(stages, vec![Stage::DownloadingAudio]);
}

#[test]
fn merge_first_progress_with_speed_has_zero_eta() {
    let fixture = include_str!("fixtures/download/merge.stdout.txt");
    let mut found = false;
    for line in fixture.lines() {
        if let Ok(OutputLine::Progress(p)) = parse_line(line)
            && p.speed_bps.is_some()
        {
            assert_eq!(p.eta_secs, Some(0));
            found = true;
            break;
        }
    }
    assert!(found, "expected a progress line with a speed");
}
