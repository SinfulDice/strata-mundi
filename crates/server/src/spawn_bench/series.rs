//! The same simulation in many worlds, and what its results are worth.

use std::num::NonZero;
use std::panic::resume_unwind;
use std::sync::atomic::{AtomicU64, Ordering};

/// 19 times out of 20.
const Z: f32 = 1.96;

/// What `play` says of each world from 1 to `worlds`, in order: all of them, or the first
/// that could not be played.
pub fn series<T: Send>(worlds: u64, play: impl Fn(u64) -> Option<T> + Sync) -> Result<Vec<T>, u64> {
    let threads = std::thread::available_parallelism().map_or(1, NonZero::get);
    let next = AtomicU64::new(1);
    let work = || {
        let mut done = Vec::new();
        loop {
            let seed = next.fetch_add(1, Ordering::Relaxed);
            if seed > worlds {
                return done;
            }
            done.push((seed, play(seed)));
        }
    };
    let mut all: Vec<(u64, Option<T>)> = std::thread::scope(|scope| {
        let threads: Vec<_> = (0..threads).map(|_| scope.spawn(work)).collect();
        let done = threads.into_iter().map(|thread| thread.join());
        done.flat_map(|done| done.unwrap_or_else(|panic| resume_unwind(panic)))
            .collect()
    });
    all.sort_by_key(|&(seed, _)| seed);
    (all.into_iter())
        .map(|(seed, result)| result.ok_or(seed))
        .collect()
}

pub fn median(mut values: Vec<f32>) -> f32 {
    values.sort_by(f32::total_cmp);
    values.get(values.len() / 2).copied().unwrap_or(0.0)
}

/// Where the true share most likely is, in percent: Wilson's interval.
pub fn likely(count: usize, all: usize) -> (f32, f32) {
    let (n, share) = (all.max(1) as f32, count as f32 / all.max(1) as f32);
    let middle = share + Z * Z / (2.0 * n);
    let half = Z * (share * (1.0 - share) / n + Z * Z / (4.0 * n * n)).sqrt();
    let scale = 100.0 / (1.0 + Z * Z / n);
    ((middle - half) * scale, (middle + half) * scale)
}

/// The mean, and how far from it the true one may be.
pub fn mean_error(values: &[f32]) -> (f32, f32) {
    let n = values.len().max(1) as f32;
    let mean = values.iter().sum::<f32>() / n;
    let spread = values
        .iter()
        .map(|value| (value - mean).powi(2))
        .sum::<f32>();
    (mean, Z * (spread / (n - 1.0).max(1.0) / n).sqrt())
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn a_world_that_fails_is_told_and_never_left_out() {
        let all = series(40, |seed| Some(seed * 2)).unwrap();
        assert_eq!(all, (1..=40).map(|seed| seed * 2).collect::<Vec<_>>());
        assert_eq!(series(40, |seed| (seed != 7).then_some(seed)), Err(7));
        let broken = || {
            let _ = series(5, |seed| {
                assert_ne!(seed, 2);
                Some(seed)
            });
        };
        assert!(std::panic::catch_unwind(broken).is_err());
    }
}
