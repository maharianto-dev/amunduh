//! E2E tests for the speed panel and the Speed Summary (spec §6), against the fake yt-dlp.

use std::path::Path;

use amunduh_core::download::DownloadState;

use super::download_run::{click, launch, wait_for_state};
use super::support::{label_containing, label_exists};
use super::video_entry::wait_for_label;

/// Milliseconds between replayed yt-dlp lines, so each Stage stays visible.
const LINE_DELAY_MS: u64 = 300;
const IDLE: &str = "Nothing is downloading right now.";

/// Video at 4 KiB/s then 1 KiB/s, audio at 512 B/s, then a merge into `merged`.
fn staged_stdout(dir: &Path, merged: &Path) -> String {
    let mut out = format!(
        "[download] Destination: {}\n",
        dir.join("v.f1.mp4").display()
    );
    out.push_str("amunduh-progress downloading 100 1000 NA 4096.0 9\n");
    for _ in 0..3 {
        out.push_str("amunduh-progress downloading 300 1000 NA 1024.0 7\n");
    }
    out.push_str(&format!(
        "[download] Destination: {}\n",
        dir.join("v.f2.webm").display()
    ));
    for _ in 0..5 {
        out.push_str("amunduh-progress downloading 10 100 NA 512.0 5\n");
    }
    out.push_str(&format!(
        "[Merger] Merging formats into \"{}\"\n",
        merged.display()
    ));
    out.push_str(&format!("amunduh-filepath {}\n", merged.display()));
    out
}

#[test]
fn panel_shows_stage_changes_and_the_readout() {
    let dir = tempfile::tempdir().unwrap();
    let merged = dir.path().join("v.webm");
    std::fs::write(&merged, vec![0u8; 4096]).unwrap();
    let mut h = launch(
        dir.path(),
        &staged_stdout(dir.path(), &merged),
        "",
        "0",
        Some(LINE_DELAY_MS),
    );
    click(&mut h.test, "Download now");

    assert!(wait_for_label(&mut h.test, "Downloading Video"));
    for caption in ["Stage", "Progress", "Speed", "Min", "Max", "Avg", "ETA"] {
        assert!(
            label_exists(&h.test, caption),
            "missing readout caption {caption}"
        );
    }
    assert!(wait_for_label(&mut h.test, "30.0%"));
    assert!(label_exists(&h.test, "0:07"));
    assert!(label_exists(&h.test, "Video"));

    assert!(wait_for_label(&mut h.test, "Downloading Audio"));
    assert!(wait_for_label(&mut h.test, "512 B/s"));
    // The current speed is 512 B/s, so 4.0 KiB/s can only be the sampled Max.
    assert!(label_exists(&h.test, "4.0 KiB/s"));
    assert!(label_exists(&h.test, "Audio"));
    assert!(label_exists(&h.test, "Video"));

    assert!(wait_for_label(&mut h.test, "Merging"));
    assert!(wait_for_state(&mut h.test, &h.store, DownloadState::Done));
    assert!(wait_for_label(&mut h.test, IDLE));
}

#[test]
fn speed_summary_is_saved_on_done() {
    let dir = tempfile::tempdir().unwrap();
    let merged = dir.path().join("v.webm");
    std::fs::write(&merged, vec![0u8; 4096]).unwrap();
    let mut h = launch(
        dir.path(),
        &staged_stdout(dir.path(), &merged),
        "",
        "0",
        Some(LINE_DELAY_MS),
    );
    click(&mut h.test, "Download now");
    assert!(wait_for_state(&mut h.test, &h.store, DownloadState::Done));

    let downloads = h.store.list_downloads().unwrap();
    assert_eq!(downloads.len(), 1);
    assert_eq!(downloads[0].state, DownloadState::Done);
    let summary = downloads[0].speed_summary.expect("Speed Summary saved");
    assert_eq!(summary.final_size_bytes, 4096);
    assert_eq!(summary.max_bps, 4096);
    assert!(summary.min_bps <= summary.avg_bps && summary.avg_bps <= summary.max_bps);
    assert!(summary.total_time_ms > 0);
    click(&mut h.test, "Done");
    assert!(label_containing(&h.test, "took "));
}
