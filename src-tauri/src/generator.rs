//! Simplified normal-distribution `Vec<i32>` input generator for ride durations.
//!
//! Generates `Vec<i32>` vectors of length `N` drawn from $\mathcal{N}(\mu, \sigma^2)$
//! (default $\mu = 600\text{ s}$, $\sigma = 180\text{ s}$) rounded and saturatingly cast to `i32`.
//!
//! Implements: OVR-03, OVR-04, ALG-03, ALG-04, ALG-05, ALG-06

use std::f64::consts::TAU;
use std::time::{SystemTime, UNIX_EPOCH};

pub const DEFAULT_START_N: usize = 10;
pub const DEFAULT_END_N: usize = 5010;
pub const DEFAULT_STEP_N: usize = 100;
/// Default mean ride duration in seconds (10 minutes = 600s).
pub const DEFAULT_MEAN: f64 = 600.0;
/// Default standard deviation of ride duration in seconds (3 minutes = 180s).
pub const DEFAULT_STD_DEV: f64 = 180.0;

/// Steps a 64-bit SplitMix64 state and returns a uniform `f64` in `(0.0, 1.0]`.
#[inline]
fn next_uniform_open01(state: &mut u64) -> f64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    let bits = (z >> 11) + 1;
    (bits as f64) * (1.0 / ((1u64 << 53) as f64))
}

/// Rounds an `f64` to the nearest integer and saturatingly casts to `i32`.
///
/// Implements: ALG-04
#[inline]
pub fn round_and_saturate_to_i32(value: f64) -> i32 {
    if value.is_nan() {
        return 0;
    }
    value.round().clamp(f64::from(i32::MIN), f64::from(i32::MAX)) as i32
}

/// Generates a `Vec<i32>` of length `n` sampled from $\mathcal{N}(\text{mean}, \text{std\_dev}^2)$
/// using the Box-Muller transform.
///
/// Implements: OVR-04, ALG-03, ALG-04
pub fn generate_normal_vec(n: usize, mean: f64, std_dev: f64, seed: Option<u64>) -> Vec<i32> {
    let mut state = seed.unwrap_or_else(|| {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0xDEAD_BEEF_CAFE_BABEu64)
    }) ^ (n as u64).wrapping_mul(0xD6E8_FEB8_6659_FD93);

    let sigma = std_dev.abs();
    let mut out = Vec::with_capacity(n);

    while out.len() < n {
        let u1 = next_uniform_open01(&mut state);
        let u2 = next_uniform_open01(&mut state);
        let radius = (-2.0 * u1.ln()).sqrt() * sigma;
        let theta = TAU * u2;

        out.push(round_and_saturate_to_i32(mean + radius * theta.cos()));
        if out.len() < n {
            out.push(round_and_saturate_to_i32(mean + radius * theta.sin()));
        }
    }

    out
}

/// Generates the sequence of benchmark input sizes from `start_n` to `end_n` inclusive,
/// stepping by `step_n` (`10..=5010` step `100` -> 51 sizes).
///
/// Implements: OVR-03, ALG-05
pub fn generate_size_sequence(start_n: usize, end_n: usize, step_n: usize) -> Vec<usize> {
    let step = step_n.max(1);
    if start_n > end_n {
        return Vec::new();
    }
    (start_n..=end_n).step_by(step).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Implements: OVR-03, ALG-05, ALG-06
    #[test]
    fn test_spanning_sizes_10_to_5010_step_100() {
        let sizes = generate_size_sequence(DEFAULT_START_N, DEFAULT_END_N, DEFAULT_STEP_N);
        assert_eq!(sizes.len(), 51);
        assert_eq!(sizes.first().copied(), Some(10));
        assert_eq!(sizes.last().copied(), Some(5010));

        for &n in &sizes {
            let v = generate_normal_vec(n, DEFAULT_MEAN, DEFAULT_STD_DEV, Some(42));
            assert_eq!(v.len(), n);
        }
    }

    /// Implements: OVR-04, ALG-03, ALG-06
    #[test]
    fn test_seeded_generation_is_deterministic() {
        let a = generate_normal_vec(210, DEFAULT_MEAN, DEFAULT_STD_DEV, Some(1337));
        let b = generate_normal_vec(210, DEFAULT_MEAN, DEFAULT_STD_DEV, Some(1337));
        let c = generate_normal_vec(210, DEFAULT_MEAN, DEFAULT_STD_DEV, Some(1338));
        assert_eq!(a, b);
        assert_ne!(a, c);
    }

    /// Implements: ALG-04
    #[test]
    fn test_round_and_saturate_to_i32() {
        assert_eq!(round_and_saturate_to_i32(14.6), 15);
        assert_eq!(round_and_saturate_to_i32(-14.6), -15);
        assert_eq!(round_and_saturate_to_i32(1e18), i32::MAX);
        assert_eq!(round_and_saturate_to_i32(-1e18), i32::MIN);
        assert_eq!(round_and_saturate_to_i32(f64::NAN), 0);
    }

    /// Implements: OVR-04, ALG-03, ALG-04, ALG-06
    #[test]
    fn test_normal_distribution_statistical_plausibility() {
        let n = 5010;
        let samples = generate_normal_vec(n, DEFAULT_MEAN, DEFAULT_STD_DEV, Some(42));
        let sample_mean = samples.iter().map(|&x| f64::from(x)).sum::<f64>() / (n as f64);
        let variance = samples
            .iter()
            .map(|&x| (f64::from(x) - sample_mean).powi(2))
            .sum::<f64>()
            / ((n - 1) as f64);
        let sample_std_dev = variance.sqrt();

        assert!((sample_mean - DEFAULT_MEAN).abs() < 15.0);
        assert!((sample_std_dev - DEFAULT_STD_DEV).abs() < 15.0);
    }
}
