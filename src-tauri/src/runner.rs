//! High-resolution Rust benchmark runner, timing harness (`std::time::Instant` + `std::hint::black_box`),
//! atomic cancellation state, and Tauri IPC event emitter.
//!
//! Implements: OVR-01, OVR-02, OVR-05, OVR-06, RUN-01, RUN-02, RUN-03, RUN-04, RUN-05, RUN-06

use crate::algorithm::{BenchmarkAlgorithm, QueueWaitEtaProjection};
use crate::generator::{
    DEFAULT_END_N, DEFAULT_MEAN, DEFAULT_START_N, DEFAULT_STD_DEV, DEFAULT_STEP_N,
    generate_normal_vec, generate_size_sequence,
};
use serde::{Deserialize, Serialize};
use std::hint::black_box;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

/// Small delay between benchmark steps so live chart updates animate smoothly in the frontend.
const STEP_PACING_DELAY: Duration = Duration::from_millis(25);

/// Configuration payload received from the SvelteKit frontend when invoking `start_benchmark`.
///
/// Implements: OVR-03, OVR-04, RUN-01
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BenchmarkConfig {
    pub start_n: usize,
    pub end_n: usize,
    pub step_n: usize,
    pub mean: f64,
    pub std_dev: f64,
    pub seed: Option<u64>,
    pub trials_per_size: usize,
}

impl Default for BenchmarkConfig {
    fn default() -> Self {
        Self {
            start_n: DEFAULT_START_N,
            end_n: DEFAULT_END_N,
            step_n: DEFAULT_STEP_N,
            mean: DEFAULT_MEAN,
            std_dev: DEFAULT_STD_DEV,
            seed: Some(42),
            trials_per_size: 1,
        }
    }
}

impl BenchmarkConfig {
    /// Validates parameters before launching a benchmark run.
    pub fn validate(&self) -> Result<(), String> {
        if self.start_n == 0 {
            return Err("start_n must be at least 1.".to_string());
        }
        if self.end_n < self.start_n {
            return Err(format!(
                "end_n ({}) must be greater than or equal to start_n ({}).",
                self.end_n, self.start_n
            ));
        }
        if self.step_n == 0 {
            return Err("step_n must be at least 1.".to_string());
        }
        if !self.mean.is_finite() {
            return Err("mean (μ) must be a finite number.".to_string());
        }
        if !self.std_dev.is_finite() || self.std_dev <= 0.0 {
            return Err("std_dev (σ) must be a finite positive number (> 0).".to_string());
        }
        Ok(())
    }
}

/// Incremental per-`N` measurement emitted on the `benchmark:progress` Tauri event.
///
/// Implements: RUN-03, RUN-04
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BenchmarkProgressPayload {
    pub step_index: usize,
    pub total_steps: usize,
    pub n: usize,
    pub brute_force_ns: u64,
    pub brute_force_duration_us: f64,
    pub optimized_ns: u64,
    pub optimized_duration_us: f64,
    pub speedup_ratio: f64,
    pub outputs_match: bool,
    pub brute_output_preview: String,
    pub optimized_output_preview: String,
}

/// Completion summary emitted on the `benchmark:complete` Tauri event.
///
/// Implements: RUN-06
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BenchmarkSummary {
    pub algorithm_name: String,
    pub algorithm_description: String,
    pub brute_force_complexity: String,
    pub optimized_complexity: String,
    pub total_steps: usize,
    pub completed_steps: usize,
    pub all_outputs_match: bool,
    pub total_elapsed_ms: f64,
}

/// Shared atomic state for cancelling an in-progress benchmark sweep.
///
/// Implements: RUN-02, RUN-05
#[derive(Clone, Default)]
pub struct BenchmarkCancelState {
    cancelled: Arc<AtomicBool>,
}

impl BenchmarkCancelState {
    pub fn new() -> Self {
        Self {
            cancelled: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn reset(&self) {
        self.cancelled.store(false, Ordering::SeqCst);
    }

    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::SeqCst);
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::SeqCst)
    }
}

/// Measures a single input size `n` for the given `algorithm`, keeping input generation and
/// vector cloning strictly outside the timed sections and wrapping inputs/outputs in `black_box`.
///
/// Implements: OVR-02, OVR-05, RUN-03, RUN-04
pub fn measure_single_size<A: BenchmarkAlgorithm>(
    algorithm: &A,
    config: &BenchmarkConfig,
    n: usize,
    step_index: usize,
    total_steps: usize,
) -> BenchmarkProgressPayload {
    let trials = config.trials_per_size.max(1);

    let mut total_brute_ns: u128 = 0;
    let mut total_opt_ns: u128 = 0;
    let mut last_outputs_match = true;
    let mut brute_preview = String::new();
    let mut opt_preview = String::new();

    for trial in 0..trials {
        let trial_seed = config
            .seed
            .map(|s| s.wrapping_add((trial as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)));

        // 1. Generate Vec<i32> of length N strictly outside the timed section (OVR-04, RUN-03)
        let generated_input = generate_normal_vec(n, config.mean, config.std_dev, trial_seed);

        // 2. Clone identical vectors for Brute Force and Optimized before starting timers (OVR-05, RUN-03)
        let brute_input = generated_input.clone();
        let opt_input = generated_input;

        // 3. Time Brute Force with Instant::now() + black_box (RUN-03)
        let brute_start = Instant::now();
        let brute_output = black_box(algorithm.run_brute_force(black_box(brute_input.as_slice())));
        let brute_elapsed_ns = brute_start.elapsed().as_nanos();

        // 4. Time Optimized with Instant::now() + black_box (RUN-03)
        let opt_start = Instant::now();
        let opt_output = black_box(algorithm.run_optimized(black_box(opt_input.as_slice())));
        let opt_elapsed_ns = opt_start.elapsed().as_nanos();

        total_brute_ns += brute_elapsed_ns;
        total_opt_ns += opt_elapsed_ns;

        let matches = brute_output == opt_output;
        last_outputs_match = last_outputs_match && matches;

        if trial == 0 {
            brute_preview = algorithm.format_output_preview(&brute_output);
            opt_preview = algorithm.format_output_preview(&opt_output);
        }
    }

    let avg_brute_ns = (total_brute_ns / (trials as u128)).max(1) as u64;
    let avg_opt_ns = (total_opt_ns / (trials as u128)).max(1) as u64;

    let brute_force_duration_us = (avg_brute_ns as f64) / 1_000.0;
    let optimized_duration_us = (avg_opt_ns as f64) / 1_000.0;
    let speedup_ratio = (avg_brute_ns as f64) / (avg_opt_ns.max(1) as f64);

    BenchmarkProgressPayload {
        step_index,
        total_steps,
        n,
        brute_force_ns: avg_brute_ns,
        brute_force_duration_us,
        optimized_ns: avg_opt_ns,
        optimized_duration_us,
        speedup_ratio,
        outputs_match: last_outputs_match,
        brute_output_preview: brute_preview,
        optimized_output_preview: opt_preview,
    }
}

/// Runs a complete benchmark sweep across all configured sizes (`start_n..=end_n`, step `step_n`),
/// invoking `on_progress` after each step and checking `cancel_state` between steps.
///
/// Implements: OVR-03, OVR-06, RUN-02, RUN-03, RUN-04, RUN-05, RUN-06
pub fn execute_benchmark_sweep<F>(
    config: &BenchmarkConfig,
    cancel_state: &BenchmarkCancelState,
    mut on_progress: F,
) -> Result<(Vec<BenchmarkProgressPayload>, BenchmarkSummary, bool), String>
where
    F: FnMut(&BenchmarkProgressPayload),
{
    config.validate()?;

    let algorithm = QueueWaitEtaProjection;
    let sizes = generate_size_sequence(config.start_n, config.end_n, config.step_n);
    let total_steps = sizes.len();

    let sweep_start = Instant::now();
    let mut results = Vec::with_capacity(total_steps);
    let mut all_outputs_match = true;
    let mut was_cancelled = false;

    for (idx, &n) in sizes.iter().enumerate() {
        if cancel_state.is_cancelled() {
            was_cancelled = true;
            break;
        }

        let step_index = idx + 1;
        let payload = measure_single_size(&algorithm, config, n, step_index, total_steps);
        if !payload.outputs_match {
            all_outputs_match = false;
        }

        on_progress(&payload);
        results.push(payload);

        if step_index < total_steps && !cancel_state.is_cancelled() {
            thread::sleep(STEP_PACING_DELAY);
        }
    }

    let total_elapsed_ms = sweep_start.elapsed().as_secs_f64() * 1_000.0;
    let summary = BenchmarkSummary {
        algorithm_name: algorithm.name().to_string(),
        algorithm_description: algorithm.description().to_string(),
        brute_force_complexity: algorithm.brute_force_complexity().to_string(),
        optimized_complexity: algorithm.optimized_complexity().to_string(),
        total_steps,
        completed_steps: results.len(),
        all_outputs_match,
        total_elapsed_ms,
    };

    Ok((results, summary, was_cancelled))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Verifies that the benchmark sweep runner executes all 51 steps (N = 10..=5010, step 100),
    /// records positive nanosecond/microsecond timings, and confirms 100% output equivalence.
    /// Implements: OVR-02, OVR-03, OVR-05, RUN-01, RUN-03, RUN-04, RUN-06
    #[test]
    fn test_full_benchmark_sweep_51_steps() {
        let config = BenchmarkConfig::default();
        let cancel_state = BenchmarkCancelState::new();
        let mut streamed_count = 0usize;

        let (results, summary, cancelled) =
            execute_benchmark_sweep(&config, &cancel_state, |payload| {
                streamed_count += 1;
                assert_eq!(payload.step_index, streamed_count);
                assert!(payload.outputs_match, "Mismatch at N = {}", payload.n);
                assert!(payload.brute_force_ns > 0);
                assert!(payload.optimized_ns > 0);
            })
            .expect("sweep should succeed");

        assert!(!cancelled);
        assert_eq!(streamed_count, 51);
        assert_eq!(results.len(), 51);
        assert_eq!(results.first().map(|r| r.n), Some(10));
        assert_eq!(results.last().map(|r| r.n), Some(5010));
        assert_eq!(summary.total_steps, 51);
        assert_eq!(summary.completed_steps, 51);
        assert!(summary.all_outputs_match);

        // At N = 5010, verify the Optimized min-heap implementation is significantly faster than Brute Force
        let last = results.last().unwrap();
        println!(
            "N={} -> Brute Force: {:.2} us, Optimized (Min-Heap): {:.2} us, Speedup: {:.2}x ({})",
            last.n,
            last.brute_force_duration_us,
            last.optimized_duration_us,
            last.speedup_ratio,
            last.brute_output_preview
        );
        assert!(
            last.speedup_ratio > 1.5,
            "Expected Optimized min-heap to be faster than Brute Force at N=5010, got {:.2}x",
            last.speedup_ratio
        );
    }

    /// Verifies atomic cancellation halts an in-progress benchmark sweep cleanly.
    /// Implements: RUN-05, RUN-06
    #[test]
    fn test_benchmark_cancellation() {
        let config = BenchmarkConfig::default();
        let cancel_state = BenchmarkCancelState::new();

        let (results, summary, cancelled) =
            execute_benchmark_sweep(&config, &cancel_state, |payload| {
                if payload.step_index == 5 {
                    cancel_state.cancel();
                }
            })
            .expect("sweep should return cleanly on cancel");

        assert!(cancelled);
        assert_eq!(results.len(), 5);
        assert_eq!(summary.completed_steps, 5);
    }
}
