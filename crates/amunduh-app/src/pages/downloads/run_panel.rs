//! The running Download's Stage and progress, and the result of the last one (spec §6).

use amunduh_core::download::Download;
use amunduh_core::download_run::parse::Progress;
use freya::prelude::*;

use crate::download_runner::{ActiveRun, use_download_runner};

/// Shown while no Download has run yet.
pub(crate) const PLACEHOLDER: &str = "Your downloads will appear here.";
/// The color of error text.
const ERROR_TEXT: (u8, u8, u8) = (255, 140, 140);

/// The run panel under the Download form.
#[derive(PartialEq)]
pub(crate) struct RunPanel;

impl Component for RunPanel {
    fn render(&self) -> impl IntoElement {
        let runner = use_download_runner();
        if let Some(run) = runner.active() {
            return running(&run, move || runner.cancel());
        }
        match runner.last_finished() {
            Some(download) => finished(&download),
            None => label().text(PLACEHOLDER).into_element(),
        }
    }
}

fn running(run: &ActiveRun, cancel: impl Fn() + 'static) -> Element {
    let stage = run.stage.map_or("Starting…", |stage| stage.label());
    let mut column = rect()
        .vertical()
        .spacing(4.)
        .child(label().text(format!("Downloading: {}", run.download.title)))
        .child(label().text(stage));
    if let Some(progress) = run.progress {
        column = column.child(label().text(progress_text(&progress)));
    }
    rect()
        .horizontal()
        .spacing(12.)
        .cross_align(Alignment::Center)
        .child(column)
        .child(Button::new().on_press(move |_| cancel()).child("Cancel"))
        .into_element()
}

fn finished(download: &Download) -> Element {
    let state = download.state.label();
    let mut column = rect()
        .vertical()
        .spacing(4.)
        .child(label().text(format!("{state}: {}", download.title)));
    if let Some(path) = &download.output_path {
        column = column.child(label().text(format!("Saved to {}", path.display())));
    }
    if let Some(message) = &download.error_message {
        column = column.child(label().text(message.clone()).color(ERROR_TEXT));
    }
    column.into_element()
}

/// "42.0% · 1.5 MiB/s · ETA 0:07"; parts yt-dlp didn't report are left out.
fn progress_text(progress: &Progress) -> String {
    let mut parts = Vec::new();
    if let Some(percent) = progress.percent() {
        parts.push(format!("{percent:.1}%"));
    }
    if let Some(speed) = progress.speed_bps {
        parts.push(speed_text(speed));
    }
    if let Some(eta) = progress.eta_secs {
        parts.push(format!("ETA {}", eta_text(eta)));
    }
    parts.join(" · ")
}

fn speed_text(bytes_per_sec: f64) -> String {
    const KIB: f64 = 1024.0;
    const MIB: f64 = KIB * 1024.0;
    if bytes_per_sec >= MIB {
        format!("{:.1} MiB/s", bytes_per_sec / MIB)
    } else if bytes_per_sec >= KIB {
        format!("{:.1} KiB/s", bytes_per_sec / KIB)
    } else {
        format!("{bytes_per_sec:.0} B/s")
    }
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
    fn progress_text_skips_unknown_parts() {
        let progress = Progress {
            downloaded_bytes: 50,
            total_bytes: Some(200),
            speed_bps: None,
            eta_secs: None,
        };
        assert_eq!(progress_text(&progress), "25.0%");

        let progress = Progress {
            downloaded_bytes: 50,
            total_bytes: Some(100),
            speed_bps: Some(2048.0),
            eta_secs: Some(3),
        };
        assert_eq!(progress_text(&progress), "50.0% · 2.0 KiB/s · ETA 0:03");
    }
}
