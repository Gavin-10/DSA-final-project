//! Pluggable Brute Force vs. Optimized DSA algorithm trait and implementation:
//! **Task 3 — Greedy Waiting-Ride Driver Assignment (Earliest Available Driver)**.
//!
//! Given $N$ queued rides (whose durations in seconds come from the normally distributed
//! `Vec<i32>`) and $D = \max(1, \lfloor N / 2 \rfloor)$ on-duty drivers, the algorithm makes
//! the greedy choice at every step: assign the next waiting ride in FIFO order to whichever
//! driver becomes free the soonest (`min free_at`, breaking ties by lowest `driver_id`).
//!
//! - **Brute Force ($O(N \cdot D) = O(n^2)$):** Stores driver availability in a flat `Vec<i64>`
//!   and linearly scans all $D$ drivers for every waiting ride.
//! - **Optimized ($O(N \log D) = O(n \log n)$):** Stores drivers in a custom **Min-Heap Priority
//!   Queue** (`MinHeap<DriverHeapEntry>`) ordered by `(free_at_sec, driver_id)` so extracting
//!   the earliest available driver and updating their completion time takes $O(\log D)$.
//!
//! Implements: OVR-01, OVR-02, OVR-05, ALG-01, ALG-02, ALG-06

use crate::min_heap::MinHeap;
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::fmt::Debug;

/// Reusable trait pairing a Brute Force implementation and an Optimized implementation
/// over `&[i32]` slices with verifiable output equivalence (`Output: PartialEq`).
///
/// Implements: ALG-01
pub trait BenchmarkAlgorithm: Send + Sync {
    type Output: PartialEq + Debug + Serialize;

    /// Human-readable name of the DSA problem.
    fn name(&self) -> &'static str;

    /// Concise summary of the problem and both approaches.
    fn description(&self) -> &'static str;

    /// Asymptotic time complexity label for the Brute Force implementation.
    fn brute_force_complexity(&self) -> &'static str;

    /// Asymptotic time complexity label for the Optimized implementation.
    fn optimized_complexity(&self) -> &'static str;

    /// Executes the Brute Force implementation on `input`.
    fn run_brute_force(&self, input: &[i32]) -> Self::Output;

    /// Executes the Optimized implementation on `input`.
    fn run_optimized(&self, input: &[i32]) -> Self::Output;

    /// Formats a short preview of `output` for telemetry payloads.
    fn format_output_preview(&self, output: &Self::Output) -> String;
}

/// Projected dispatch assignment for a single waiting ride in the FIFO queue.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RideEtaProjection {
    pub ride_id: usize,
    pub assigned_driver_id: usize,
    pub pickup_eta_ms: i64,
    pub completion_eta_ms: i64,
}

/// Min-heap node representing an on-duty driver's earliest free timestamp and ID.
///
/// Because [`MinHeap`] natively keeps the smallest element at the root (`data[0]`), `Ord` uses
/// natural ascending order: smallest `free_at_sec` first, breaking ties by smallest `driver_id`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct DriverHeapEntry {
    free_at_sec: i64,
    driver_id: usize,
}

impl Ord for DriverHeapEntry {
    #[inline]
    fn cmp(&self, other: &Self) -> Ordering {
        self.free_at_sec
            .cmp(&other.free_at_sec)
            .then_with(|| self.driver_id.cmp(&other.driver_id))
    }
}

impl PartialOrd for DriverHeapEntry {
    #[inline]
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Normalizes a raw `i32` sample from $\mathcal{N}(\mu, \sigma^2)$ into a positive ride
/// duration in seconds (`>= 1`).
#[inline]
fn normalize_ride_duration_sec(raw: i32) -> i64 {
    i64::from(raw).abs().max(1)
}

/// Task 3: Greedy Waiting-Ride Driver Assignment comparing $O(n^2)$ linear scan
/// against $O(n \log n)$ Min-Heap Priority Queue selection.
///
/// Implements: ALG-01, ALG-02
pub struct QueueWaitEtaProjection;

impl BenchmarkAlgorithm for QueueWaitEtaProjection {
    type Output = Vec<RideEtaProjection>;

    fn name(&self) -> &'static str {
        "Task 3: Greedy Waiting-Ride Driver Assignment (Linear Scan vs. Min-Heap)"
    }

    fn description(&self) -> &'static str {
        "Greedily assigns each queued ride to the earliest available on-duty driver (min free_at), \
         comparing an O(n²) linear scan over a driver Vec against an O(n log n) custom Min-Heap Priority Queue (MinHeap)."
    }

    fn brute_force_complexity(&self) -> &'static str {
        "O(W · D) ≈ O(n²)"
    }

    fn optimized_complexity(&self) -> &'static str {
        "O(W log D) ≈ O(n log n)"
    }

    /// Brute Force implementation ($O(W \cdot D) \approx O(n^2)$):
    ///
    /// - **Data Structure:** `driver_free_at: Vec<i64>` of length $D = \max(1, \lfloor N / 2 \rfloor)$.
    /// - **Greedy Algorithm:** For each waiting ride in FIFO order, linearly scans all $D$ drivers
    ///   to find the driver with the minimum `free_at_sec` (tie-broken by lowest `driver_id`),
    ///   assigns the ride, and adds the ride's duration to that driver's `free_at_sec`.
    ///
    /// @input input: the unsorted list of ride duration in seconds
    fn run_brute_force(&self, input: &[i32]) -> Self::Output {
        // If the input is empty, return an empty array
        if input.is_empty() {
            return Vec::new();
        }

        // Get the length of the input
        let n = input.len();
        // For simulation purposes, there are 20% as many drivers as needed rides
        let driver_count = (n / 5).max(1);
        // Create a new array of 'Driver free at' times, filled with 0s of type uint_64 equivalent, and of capacity driver_count
        let mut driver_free_at = vec![0_i64; driver_count];
        // Create the array of projections with capacity n
        let mut projections = Vec::with_capacity(n);

        // Rust for loop syntax: iterate over the inputs, and include the current index as ride_id, the current value is raw_duration with reference type
        for (ride_id, &raw_duration) in input.iter().enumerate() {
            // Just a type cast
            let duration_sec = normalize_ride_duration_sec(raw_duration);

            // Linear O(D) scan across all on-duty drivers to find the earliest available driver
            let mut best_driver_id = 0;
            let mut best_free_at = driver_free_at[0];

            // calculate best driver by finding lowest free-at time by brute force
            for (driver_id, &free_at) in driver_free_at.iter().enumerate().skip(1) {
                if free_at < best_free_at {
                    best_free_at = free_at;
                    best_driver_id = driver_id;
                }
            }

            // At the best match ride to the associated driver, updating their free-at time
            let start_sec = best_free_at;
            let completion_sec = start_sec + duration_sec;
            driver_free_at[best_driver_id] = completion_sec;

            // Push all of this data onto the projections array
            projections.push(RideEtaProjection {
                ride_id,
                assigned_driver_id: best_driver_id,
                pickup_eta_ms: start_sec * 1_000,
                completion_eta_ms: completion_sec * 1_000,
            });
        }

        // Return the array of projections
        projections
    }

    /// Optimized implementation ($O(W \log D) \approx O(n \log n)$):
    ///
    /// - **Data Structure:** A custom **Min-Heap Priority Queue** (`MinHeap<DriverHeapEntry>`)
    ///   containing all $D = \max(1, \lfloor N / 5 \rfloor)$ on-duty drivers ordered by
    ///   `(free_at_sec, driver_id)`.
    /// - **Greedy Algorithm:** For each waiting ride in FIFO order, pops the root of the
    ///   Min-Heap (`pop()`) to extract the earliest available driver in $O(\log D)$ time,
    ///   advances their `free_at_sec` by the ride duration, and pushes the updated driver
    ///   back onto the heap (`push()`) in $O(\log D)$ time.
    ///
    /// @input input: the unsorted list of ride duration in seconds
    fn run_optimized(&self, input: &[i32]) -> Self::Output {
        // return empty array if input is empty
        if input.is_empty() {
            return Vec::new();
        }

        // Get input length
        let n = input.len();
        // Simulate 20% as many drivers as rides
        let driver_count = (n / 5).max(1);

        // Assign initial drivers to an array by:
        // iterating from 0 to driver driver count
        // using a map function by a lambda with input driver id (the index), and output a driver heap entry
        // create the driver heap entry with initial values of free_at_sec = 0, and driver_id = driver_id
        // collect needed to execute pipeline (like streams in java)
        let initial_drivers: Vec<DriverHeapEntry> = (0..driver_count)
            .map(|driver_id| DriverHeapEntry {
                free_at_sec: 0,
                driver_id,
            })
            .collect();
        // Initialize the custom min-heap in O(D) time using bottom-up heapify
        let mut driver_heap = MinHeap::from_vec(initial_drivers);

        // Initialize projections
        let mut projections = Vec::with_capacity(n);

        // Iterate over the inputs, accessing the index through ride_id, and the input through raw_duration of reference type
        for (ride_id, &raw_duration) in input.iter().enumerate() {
            // Type cast
            let duration_sec = normalize_ride_duration_sec(raw_duration);

            // Pop the earliest available driver from the root of the Min-Heap in O(log D) time
            let mut earliest_driver = driver_heap
                .pop()
                .expect("driver_heap always has at least 1 driver");

            // Create ride data and update the driver's next available timestamp
            let assigned_driver_id = earliest_driver.driver_id;
            let start_sec = earliest_driver.free_at_sec;
            let completion_sec = start_sec + duration_sec;
            earliest_driver.free_at_sec = completion_sec;

            // Push the updated driver back into the Min-Heap in O(log D) time
            driver_heap.push(earliest_driver);

            // Push ride data onto projections
            projections.push(RideEtaProjection {
                ride_id,
                assigned_driver_id,
                pickup_eta_ms: start_sec * 1_000,
                completion_eta_ms: completion_sec * 1_000,
            });
        }

        // Return projections
        projections
    }

    fn format_output_preview(&self, output: &Self::Output) -> String {
        match (output.first(), output.last()) {
            (Some(first), Some(last)) => format!(
                "rides={} | first: #{}->D{} ({:.1}s) | last: #{}->D{} ({:.1}s)",
                output.len(),
                first.ride_id,
                first.assigned_driver_id,
                (first.completion_eta_ms as f64) / 1_000.0,
                last.ride_id,
                last.assigned_driver_id,
                (last.completion_eta_ms as f64) / 1_000.0
            ),
            _ => "rides=0 (empty queue)".to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::generator::{
        DEFAULT_END_N, DEFAULT_MEAN, DEFAULT_START_N, DEFAULT_STD_DEV, DEFAULT_STEP_N,
        generate_normal_vec, generate_size_sequence,
    };

    /// Verifies exact output equivalence across representative sizes from N = 10 to 5010.
    /// Implements: OVR-02, OVR-05, ALG-01, ALG-02, ALG-06
    #[test]
    fn test_queue_wait_eta_equivalence_across_spanning_sizes() {
        let alg = QueueWaitEtaProjection;
        for &n in &[10usize, 110, 510, 1010, 2510, 5010] {
            let input = generate_normal_vec(n, DEFAULT_MEAN, DEFAULT_STD_DEV, Some(42));
            let brute = alg.run_brute_force(&input);
            let opt = alg.run_optimized(&input);
            assert_eq!(brute.len(), n);
            assert_eq!(
                brute, opt,
                "Brute Force and Optimized outputs diverged at N = {n}"
            );
        }
    }

    /// Verifies all 51 steps from N = 10 to 5010 (step 100) produce identical outputs.
    /// Implements: OVR-03, OVR-05, ALG-05, ALG-06
    #[test]
    fn test_full_51_step_equivalence_10_to_5010() {
        let alg = QueueWaitEtaProjection;
        let sizes = generate_size_sequence(DEFAULT_START_N, DEFAULT_END_N, DEFAULT_STEP_N);
        assert_eq!(sizes.len(), 51);

        for &n in &sizes {
            let input = generate_normal_vec(n, DEFAULT_MEAN, DEFAULT_STD_DEV, Some(99));
            let brute = alg.run_brute_force(&input);
            let opt = alg.run_optimized(&input);
            assert_eq!(brute, opt, "Mismatch at N = {n}");
        }
    }

    /// Verifies edge cases including empty slices, single elements, equal durations, and extreme i32 values.
    /// Implements: ALG-02, ALG-06
    #[test]
    fn test_queue_wait_eta_edge_cases() {
        let alg = QueueWaitEtaProjection;

        for case in [
            vec![],
            vec![300],
            vec![120, 240, 360, 480],
            vec![0; 32],
            vec![-500; 25],
            vec![i32::MIN, -1, 0, 1, i32::MAX, i32::MIN + 1, i32::MAX - 1],
        ] {
            let brute = alg.run_brute_force(&case);
            let opt = alg.run_optimized(&case);
            assert_eq!(brute, opt);
        }
    }
}
