# 002. Algorithm and Input Engine

Status: draft
Depends on: 001-overview

## Context

Because the specific DSA problem is not yet finalized, the Rust backend needs a clear, modular abstraction for pairing a brute-force implementation with an optimized implementation over `Vec<i32>` inputs, along with a normal-distribution input generator that produces reproducible or randomized test vectors for each input size `N`.

## Goals

- Define a reusable Rust trait/interface that pairs a brute-force algorithm and an optimized algorithm accepting `&[i32]` (or `Vec<i32>`) and returning a comparable output type.
- Generate `Vec<i32>` inputs of length `N` drawn from a normal distribution $\mathcal{N}(\mu, \sigma^2)$ rounded and clamped to `i32`.
- Verify for every input size `N` that the brute-force output and optimized output are equal.

## Non-goals

- Implementing a suite of unrelated input types beyond `Vec<i32>`.
- Timing orchestration and IPC event streaming (covered in `003-benchmark-runner`).

## Requirements

- **ALG-01:** Define a Rust abstraction (trait or struct pair) representing a benchmarkable problem with:
  - Problem metadata (name, description, expected brute-force time complexity label, expected optimized time complexity label).
  - `run_brute_force(input: &[i32]) -> Output`
  - `run_optimized(input: &[i32]) -> Output`
  - `Output: PartialEq + Debug + Serialize` so results can be compared for equality and serialized to the frontend.
- **ALG-02:** Provide a placeholder/reference algorithm implementation (such as Maximum Subarray Sum $O(n^2)$ vs. Kadane's $O(n)$, or Two-Sum / Closest Pair on 1D array) that satisfies the trait and can be swapped or supplemented once the final problem is chosen.
- **ALG-03:** Implement a normal-distribution generator in Rust (e.g., using `rand` and `rand_distr::Normal`) that produces a `Vec<i32>` of length `N` given:
  - `mean: f64` ($\mu$)
  - `std_dev: f64` ($\sigma > 0$)
  - `seed: Option<u64>` (optional seed for reproducible runs across trials)
- **ALG-04:** Each sampled `f64` value from $\mathcal{N}(\mu, \sigma^2)$ is rounded to the nearest integer and saturatingly cast to `i32`.
- **ALG-05:** Support generating the sequence of input sizes defined by `start_n = 10`, `end_n = 5010`, and `step_n = 100` (51 sizes total), while allowing those bounds and distribution parameters ($\mu, \sigma$, seed) to be passed from the frontend or defaulted.
- **ALG-06:** Include unit tests in Rust verifying:
  - Input vectors have the exact requested length `N` from `10` to `5010`.
  - Seeded generation is deterministic.
  - Brute-force and optimized implementations produce equal outputs on generated test vectors.

## Done when

- `cargo test` in `src-tauri` passes unit tests for normal-distribution `Vec<i32>` generation and output equality between the brute-force and optimized implementations.
- Replacing or adding the final chosen algorithm requires implementing only the algorithm module without modifying the generator or runner plumbing.

## Open questions

- **Specific DSA algorithm:** Which algorithm and output type (`i32`, `i64`, `Vec<i32>`, index pair, etc.) will be used for the final submission.
- **Default $\mu$ and $\sigma$:** Default normal distribution parameters (e.g., $\mu = 0.0, \sigma = 1000.0$) until the specific problem dictates constraints (such as non-negative weights or specific value ranges).
