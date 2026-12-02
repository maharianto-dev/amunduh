//! The speed panel's readout (spec §6) and the Speed Summary text of a
//! Done Download.

use amunduh_core::download::SpeedSummary;
use amunduh_core::download_run::parse::Progress;
use amunduh_core::download_run::speed::SpeedStats;
use amunduh_core::download_run::stage::Stage;
use freya::prelude::*;

use crate::active_run::ActiveRun;

/// Shown for a value yt-dlp hasn't reported yet.
const UNKNOWN: &str = "—";
/// Caption color; readable on both light and dark themes.
const CAPTION_COLOR: (u8, u8, u8) = (150, 150, 150);

/// A row of captioned values for the running Download.
pub(super) fn speed_readout(run: &ActiveRun) -> Element {
    let mut row = rect().horizontal().spacing(16.);
    for (caption, value) in readout_values(run.stage, run.progress, run.speed.stats()) {
        row = row.child(
            rect()
                .vertical()
                .spacing(2.)
                .child(label().text(caption).font_size(11.).color(CAPTION_COLOR))
                .child(label().text(value)),
        );
    }
    row.into_element()
}

/// Caption and value of each readout cell, in display order.
fn readout_values(
    stage: Option<Stage>,
    progress: Option<Progress>,
    stats: Option<SpeedStats>,
) -> Vec<(&'static str, String)> {
    vec![
        ("Stage", stage.map_or("Starting…", Stage::label).to_string()),
        (
            "Progress",
            or_unknown(
                progress
                    .and_then(|p| p.percent())
                    .map(|p| format!("{p:.1}%")),
            ),
        ),
        (
            "Speed",
            or_unknown(progress.and_then(|p| p.speed_bps).map(speed_text)),
        ),
        ("Min", or_unknown(stats.map(|s| speed_text(s.min_bps)))),
        ("Max", or_unknown(stats.map(|s| speed_text(s.max_bps)))),
        ("Avg", or_unknown(stats.map(|s| speed_text(s.avg_bps)))),
        (
            "ETA",
            or_unknown(progress.and_then(|p| p.eta_secs).map(eta_text)),
        ),
    ]
}

fn or_unknown(value: Option<String>) -> String {
    value.unwrap_or_else(|| UNKNOWN.to_string())
}

/// "Avg 1.0 KiB/s · Min 512 B/s · Max 2.0 KiB/s · took 0:05 · 1.2 MiB"
pub(super) fn summary_text(summary: &SpeedSummary) -> String {
    format!(
        "Avg {} · Min {} · Max {} · took {} · {}",
        speed_text(summary.avg_bps as f64),
        speed_text(summary.min_bps as f64),
        speed_text(summary.max_bps as f64),
        eta_text(summary.total_time_ms / 1000),
        size_text(summary.final_size_bytes as f64),
    )
}

fn size_text(bytes: f64) -> String {
    const KIB: f64 = 1024.0;
    const MIB: f64 = KIB * 1024.0;
    const GIB: f64 = MIB * 1024.0;
    if bytes >= GIB {
        format!("{:.1} GiB", bytes / GIB)
    } else if bytes >= MIB {
        format!("{:.1} MiB", bytes / MIB)
    } else if bytes >= KIB {
        format!("{:.1} KiB", bytes / KIB)
    } else {
        format!("{bytes:.0} B")
    }
}

pub(super) fn speed_text(bytes_per_sec: f64) -> String {
    format!("{}/s", size_text(bytes_per_sec))
}

fn eta_text(secs: u64) -> String {
    let (hours, minutes, seconds) = (secs / 3600, secs % 3600 / 60, secs % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speed_units() {
        assert_eq!(speed_text(512.0), "512 B/s");
        assert_eq!(speed_text(1536.0), "1.5 KiB/s");
        assert_eq!(speed_text(3.0 * 1024.0 * 1024.0), "3.0 MiB/s");
    }

    #[test]
    fn eta_format() {
        assert_eq!(eta_text(7), "0:07");
        assert_eq!(eta_text(65), "1:05");
        assert_eq!(eta_text(3725), "1:02:05");
    }

    #[test]
    fn readout_before_anything_is_reported() {
        let values = readout_values(None, None, None);
        let captions: Vec<&str> = values.iter().map(|(c, _)| *c).collect();
        assert_eq!(
            captions,
            ["Stage", "Progress", "Speed", "Min", "Max", "Avg", "ETA"]
        );
        assert_eq!(values[0].1, "Starting…");
        assert!(values[1..].iter().all(|(_, v)| v == UNKNOWN));
    }

    #[test]
    fn readout_with_progress_and_stats() {
        let progress = Progress {
            downloaded_bytes: 50,
            total_bytes: Some(100),
            speed_bps: Some(2048.0),
            eta_secs: Some(3),
        };
        let stats = SpeedStats {
            min_bps: 512.0,
            max_bps: 4096.0,
            avg_bps: 1536.0,
        };
        let values: Vec<String> =
            readout_values(Some(Stage::DownloadingAudio), Some(progress), Some(stats))
                .into_iter()
                .map(|(_, v)| v)
                .collect();
        assert_eq!(
            values,
            [
                "Downloading Audio",
                "50.0%",
                "2.0 KiB/s",
                "512 B/s",
                "4.0 KiB/s",
                "1.5 KiB/s",
                "0:03"
            ]
        );
    }

    #[test]
    fn summary_line() {
        let summary = SpeedSummary {
            min_bps: 512,
            max_bps: 2048,
            avg_bps: 1024,
            total_time_ms: 5_400,
            final_size_bytes: 3 * 1024 * 1024 / 2,
        };
        assert_eq!(
            summary_text(&summary),
            "Avg 1.0 KiB/s · Min 512 B/s · Max 2.0 KiB/s · took 0:05 · 1.5 MiB"
        );
    }
}
