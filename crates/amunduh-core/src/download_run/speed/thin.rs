//! Thins long runs out to a bounded number of graph points.

use super::SpeedSample;

/// Returns at most `max_points` samples in time order. Short inputs come back
/// unchanged; longer ones are split into buckets and each bucket keeps its
/// slowest and fastest sample, so the overall min and max always survive.
///
/// `max_points` must be at least 2.
pub fn thin(samples: &[SpeedSample], max_points: usize) -> Vec<SpeedSample> {
    assert!(max_points >= 2, "thin needs room for a min and a max");
    if samples.len() <= max_points {
        return samples.to_vec();
    }
    let buckets = max_points / 2;
    let bucket_len = samples.len().div_ceil(buckets);
    samples.chunks(bucket_len).flat_map(min_and_max).collect()
}

/// The slowest and fastest sample of a non-empty bucket, in time order.
fn min_and_max(bucket: &[SpeedSample]) -> Vec<SpeedSample> {
    let mut min = bucket[0];
    let mut max = bucket[0];
    for s in bucket {
        if s.bps < min.bps {
            min = *s;
        }
        if s.bps > max.bps {
            max = *s;
        }
    }
    if min.at_ms == max.at_ms {
        vec![min]
    } else if min.at_ms < max.at_ms {
        vec![min, max]
    } else {
        vec![max, min]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn samples(speeds: &[f64]) -> Vec<SpeedSample> {
        speeds
            .iter()
            .enumerate()
            .map(|(i, &bps)| SpeedSample {
                at_ms: i as u64 * 1000,
                bps,
            })
            .collect()
    }

    #[test]
    fn short_runs_are_unchanged() {
        let input = samples(&[5.0, 1.0, 9.0]);
        assert_eq!(thin(&input, 10), input);
    }

    #[test]
    fn long_runs_are_bounded_and_keep_min_and_max() {
        let speeds: Vec<f64> = (0..1000).map(|i| ((i * 37) % 101) as f64 + 10.0).collect();
        let mut speeds = speeds;
        speeds[123] = 1.0; // overall min
        speeds[777] = 5000.0; // overall max
        let out = thin(&samples(&speeds), 100);
        assert!(out.len() <= 100, "got {} points", out.len());
        assert!(out.iter().any(|s| s.at_ms == 123_000 && s.bps == 1.0));
        assert!(out.iter().any(|s| s.at_ms == 777_000 && s.bps == 5000.0));
    }

    #[test]
    fn thinned_points_stay_in_time_order() {
        let speeds: Vec<f64> = (0..500).map(|i| ((i * 53) % 97) as f64).collect();
        let out = thin(&samples(&speeds), 40);
        assert!(out.windows(2).all(|w| w[0].at_ms < w[1].at_ms));
    }

    #[test]
    fn a_flat_bucket_gives_one_point() {
        let out = thin(&samples(&[7.0; 10]), 2);
        assert_eq!(out, vec![SpeedSample { at_ms: 0, bps: 7.0 }]);
    }
}
