//! The yt-dlp command line for one Download.

use std::ffi::OsString;
use std::path::Path;

use crate::download::Download;
use crate::download_run::parse::{FILEPATH_PREFIX, PROGRESS_PREFIX};

/// Fields printed per progress update, in the order `parse_progress` reads them.
const PROGRESS_FIELDS: &str = "%(progress.status)s %(progress.downloaded_bytes)s %(progress.total_bytes)s %(progress.total_bytes_estimate)s %(progress.speed)s %(progress.eta)s";

/// The yt-dlp arguments (without the program) that download `download`.
/// `ffmpeg` is passed as `--ffmpeg-location` when given.
pub fn download_args(download: &Download, ffmpeg: Option<&Path>) -> Vec<OsString> {
    let mut args: Vec<OsString> = vec!["-f".into(), download.format_choice.selector().into()];
    if let Some(ffmpeg) = ffmpeg {
        args.push("--ffmpeg-location".into());
        args.push(ffmpeg.into());
    }
    let mut home = OsString::from("home:");
    home.push(&download.download_dir);
    args.push("-P".into());
    args.push(home);
    args.push("-o".into());
    args.push(download.filename_template.as_str().into());
    args.push("--newline".into());
    args.push("--progress".into());
    args.push("--progress-template".into());
    args.push(format!("download:{PROGRESS_PREFIX}{PROGRESS_FIELDS}").into());
    args.push("--print".into());
    args.push(format!("after_move:{FILEPATH_PREFIX}%(filepath)s").into());
    // --print implies --quiet; --no-quiet must come after it to keep Stage lines.
    args.push("--no-quiet".into());
    args.push("--no-playlist".into());
    args.push("--".into());
    args.push(format!("https://www.youtube.com/watch?v={}", download.video_id).into());
    args
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    use crate::download::{DownloadId, DownloadState};
    use crate::format::FormatChoice;

    fn sample() -> Download {
        Download {
            id: DownloadId(1),
            video_id: "jNQXAC9IVRw".into(),
            title: "Me at the zoo".into(),
            channel: "jawed".into(),
            duration_secs: None,
            thumbnail_url: None,
            format_choice: FormatChoice::best_video_and_audio(),
            download_dir: PathBuf::from("/downloads"),
            filename_template: "%(title)s [%(id)s].%(ext)s".into(),
            state: DownloadState::Queued,
            error_message: None,
            output_path: None,
            speed_summary: None,
            created_at_ms: 0,
            updated_at_ms: 0,
            finished_at_ms: None,
        }
    }

    fn as_strings(args: Vec<OsString>) -> Vec<String> {
        args.into_iter()
            .map(|a| a.to_string_lossy().into_owned())
            .collect()
    }

    #[test]
    fn full_argv_with_ffmpeg() {
        let args = as_strings(download_args(&sample(), Some(Path::new("/usr/bin/ffmpeg"))));
        assert_eq!(
            args,
            vec![
                "-f",
                "bv+ba",
                "--ffmpeg-location",
                "/usr/bin/ffmpeg",
                "-P",
                "home:/downloads",
                "-o",
                "%(title)s [%(id)s].%(ext)s",
                "--newline",
                "--progress",
                "--progress-template",
                "download:amunduh-progress %(progress.status)s %(progress.downloaded_bytes)s %(progress.total_bytes)s %(progress.total_bytes_estimate)s %(progress.speed)s %(progress.eta)s",
                "--print",
                "after_move:amunduh-filepath %(filepath)s",
                "--no-quiet",
                "--no-playlist",
                "--",
                "https://www.youtube.com/watch?v=jNQXAC9IVRw",
            ]
        );
    }

    #[test]
    fn no_ffmpeg_location_without_ffmpeg() {
        let args = as_strings(download_args(&sample(), None));
        assert!(!args.iter().any(|a| a == "--ffmpeg-location"));
    }

    #[test]
    fn no_quiet_comes_after_print() {
        let args = as_strings(download_args(&sample(), None));
        let print_idx = args.iter().position(|a| a == "--print").unwrap();
        let no_quiet_idx = args.iter().position(|a| a == "--no-quiet").unwrap();
        assert!(no_quiet_idx > print_idx);
    }

    #[test]
    fn url_is_last_after_double_dash() {
        let args = as_strings(download_args(&sample(), None));
        let dash_idx = args.iter().position(|a| a == "--").unwrap();
        assert_eq!(args.len(), dash_idx + 2);
        assert_eq!(
            args[dash_idx + 1],
            "https://www.youtube.com/watch?v=jNQXAC9IVRw"
        );
    }
}
