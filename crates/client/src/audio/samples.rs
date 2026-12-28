//! A mono sound kept in memory on 16 bits: half the size, and a noise 90 dB under the
//! loudest sound.

use std::sync::Arc;

const FULL: f32 = i16::MAX as f32;

#[derive(Debug, Clone)]
pub struct Samples(Arc<[i16]>);

impl Samples {
    /// Bytes of one sample.
    pub const SIZE: usize = size_of::<i16>();

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Between two samples: `fraction` of the way from one to the other.
    pub fn between(&self, from: usize, to: usize, fraction: f32) -> f32 {
        let (a, b) = (f32::from(self.0[from]), f32::from(self.0[to]));
        (a + (b - a) * fraction) / FULL
    }

    #[cfg(test)]
    pub fn is(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl From<Vec<f32>> for Samples {
    fn from(samples: Vec<f32>) -> Self {
        let kept = |sample: f32| (sample.clamp(-1.0, 1.0) * FULL).round() as i16;
        Self(samples.into_iter().map(kept).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sound_kept_on_16_bits_is_the_same_to_the_ear() {
        let wave: Vec<f32> = (0..1000).map(|i| (i as f32 * 0.05).sin() * 0.2).collect();
        let kept = Samples::from(wave.clone());
        for (index, sample) in wave.iter().enumerate() {
            assert!((kept.between(index, index, 0.0) - sample).abs() < 2e-5);
        }
        let loud = Samples::from(vec![3.0, -3.0]);
        assert_eq!(loud.between(0, 1, 0.0), 1.0);
        assert_eq!(loud.between(0, 1, 0.5), 0.0);
    }
}
