//! Speed samples taken while a Download runs, for the speed graph and the
//! Speed Summary (spec §6).

pub mod thin;

use crate::download::SpeedSummary;
use crate::download_run::parse::Progress;
use crate::download_run::stage::Stage;

/// Minimum time between two samples: about one per second.
pub const SAMPLE_INTERVAL_MS: u64 = 1000;

/// One speed reading, taken about once per second.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpeedSample {
    /// Milliseconds since the run started.
    pub at_ms: u64,
    /// Download speed in bytes per second.
    pub bps: f64,
}

/// The time span a Stage covered, for the graph's background bands.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StageBand {
    pub stage: Stage,
    /// Milliseconds since the run started.
    pub start_ms: u64,
    pub end_ms: u64,
}

/// Slowest, fastest and average sampled speed, in bytes per second.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpeedStats {
    pub min_bps: f64,
    pub max_bps: f64,
    pub avg_bps: f64,
}

/// Samples and Stage starts gathered during one run. Dropped once the run
/// ends; only the Speed Summary is kept.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SpeedHistory {
    samples: Vec<SpeedSample>,
    stage_starts: Vec<(u64, Stage)>,
}

impl SpeedHistory {
    /// An empty history for a run that just started.
    pub fn new() -> Self {
        Self::default()
    }

    /// Notes that `stage` started `at_ms` after the run began.
    pub fn on_stage(&mut self, at_ms: u64, stage: Stage) {
        self.stage_starts.push((at_ms, stage));
    }

    /// Records the reading's speed if a second has passed since the last
    /// sample. Readings without a speed are skipped.
    pub fn on_progress(&mut self, at_ms: u64, progress: &Progress) {
        let Some(bps) = progress.speed_bps else {
            return;
        };
        if let Some(last) = self.samples.last()
            && at_ms < last.at_ms + SAMPLE_INTERVAL_MS
        {
            return;
        }
        self.samples.push(SpeedSample { at_ms, bps });
    }

    /// Every sample so far, in time order.
    pub fn samples(&self) -> &[SpeedSample] {
        &self.samples
    }

    /// Each Stage's span; the last one runs until `now_ms`.
    pub fn bands(&self, now_ms: u64) -> Vec<StageBand> {
        self.stage_starts
            .iter()
            .enumerate()
            .map(|(i, &(start_ms, stage))| StageBand {
                stage,
                start_ms,
                end_ms: self
                    .stage_starts
                    .get(i + 1)
                    .map_or(now_ms, |&(next, _)| next),
            })
            .collect()
    }

    /// Min, max and average of the samples; `None` before the first sample.
    pub fn stats(&self) -> Option<SpeedStats> {
        let first = self.samples.first()?;
        let mut min_bps = first.bps;
        let mut max_bps = first.bps;
        let mut sum = 0.0;
        for s in &self.samples {
            min_bps = min_bps.min(s.bps);
            max_bps = max_bps.max(s.bps);
            sum += s.bps;
        }
        Some(SpeedStats {
            min_bps,
            max_bps,
            avg_bps: sum / self.samples.len() as f64,
        })
    }

    /// The Speed Summary saved when the Download is Done; `None` when no
    /// speed was ever reported (e.g. the file was already downloaded).
    pub fn summary(&self, total_time_ms: u64, final_size_bytes: u64) -> Option<SpeedSummary> {
        let stats = self.stats()?;
        Some(SpeedSummary {
            min_bps: stats.min_bps.round() as u64,
            max_bps: stats.max_bps.round() as u64,
            avg_bps: stats.avg_bps.round() as u64,
            total_time_ms,
            final_size_bytes,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn progress(speed_bps: Option<f64>) -> Progress {
        Progress {
            downloaded_bytes: 0,
            total_bytes: None,
            speed_bps,
            eta_secs: None,
        }
    }

    fn history(readings: &[(u64, f64)]) -> SpeedHistory {
        let mut h = SpeedHistory::new();
        for &(at, bps) in readings {
            h.on_progress(at, &progress(Some(bps)));
        }
        h
    }

    #[test]
    fn samples_about_once_per_second() {
        let h = history(&[
            (0, 1.0),
            (300, 2.0),
            (999, 3.0),
            (1000, 4.0),
            (1500, 5.0),
            (2100, 6.0),
        ]);
        let at: Vec<u64> = h.samples().iter().map(|s| s.at_ms).collect();
        assert_eq!(at, vec![0, 1000, 2100]);
    }

    #[test]
    fn readings_without_speed_are_skipped() {
        let mut h = SpeedHistory::new();
        h.on_progress(0, &progress(None));
        h.on_progress(10, &progress(Some(8.0)));
        assert_eq!(
            h.samples(),
            &[SpeedSample {
                at_ms: 10,
                bps: 8.0
            }]
        );
    }

    #[test]
    fn stats_are_min_max_and_mean() {
        let h = history(&[(0, 100.0), (1000, 300.0), (2000, 200.0)]);
        let stats = h.stats().expect("has samples");
        assert_eq!(stats.min_bps, 100.0);
        assert_eq!(stats.max_bps, 300.0);
        assert_eq!(stats.avg_bps, 200.0);
    }

    #[test]
    fn no_samples_no_stats() {
        assert_eq!(SpeedHistory::new().stats(), None);
    }

    #[test]
    fn summary_rounds_speeds_and_keeps_time_and_size() {
        let h = history(&[(0, 100.4), (1000, 200.6)]);
        let summary = h.summary(5_000, 42);
        assert_eq!(
            summary,
            Some(SpeedSummary {
                min_bps: 100,
                max_bps: 201,
                avg_bps: 151,
                total_time_ms: 5_000,
                final_size_bytes: 42,
            })
        );
    }

    #[test]
    fn no_samples_no_summary() {
        assert_eq!(SpeedHistory::new().summary(700, 9), None);
    }

    #[test]
    fn bands_run_until_the_next_stage_or_now() {
        let mut h = SpeedHistory::new();
        h.on_stage(0, Stage::DownloadingVideo);
        h.on_stage(4000, Stage::DownloadingAudio);
        h.on_stage(6000, Stage::Merging);
        let bands = h.bands(7500);
        assert_eq!(
            bands,
            vec![
                StageBand {
                    stage: Stage::DownloadingVideo,
                    start_ms: 0,
                    end_ms: 4000
                },
                StageBand {
                    stage: Stage::DownloadingAudio,
                    start_ms: 4000,
                    end_ms: 6000
                },
                StageBand {
                    stage: Stage::Merging,
                    start_ms: 6000,
                    end_ms: 7500
                },
            ]
        );
    }
}
