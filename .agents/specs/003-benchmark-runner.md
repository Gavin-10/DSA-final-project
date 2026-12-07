# 003. Benchmark Runner

Status: draft
Depends on: 001-overview, 002-algorithm-and-input-engine

## Context

The benchmark runner executes the brute-force and optimized algorithms across all 51 input sizes (`N = 10` to `5010`, step `100`), measures high-precision wall-clock duration for each algorithm in Rust, checks that both outputs match, and streams incremental results to the SvelteKit frontend via Tauri IPC.

```mermaid
sequenceDiagram
  participant UI as SvelteKit UI
  participant Cmd as Tauri Command
  participant Worker as Rust Background Task
  UI->>Cmd: invoke("start_benchmark", config)
  Cmd->>Worker: spawn benchmark sweep (N = 10..=5010, step 100)
  loop For each size N
    Worker->>Worker: Generate Vec<i32> of length N
    Worker->>Worker: Time run_brute_force(&input)
    Worker->>Worker: Time run_optimized(&input)
    Worker->>Worker: Assert brute_output == opt_output
    Worker-->>UI: emit("benchmark:progress", SizeResult)
  end
  Worker-->>UI: emit("benchmark:complete", Summary)
```

## Goals

- Measure execution duration of both implementations with nanosecond/microsecond resolution using `std::time::Instant`.
- Stream per-size results to the frontend as each `N` finishes so the user sees live progress and chart updates.
- Keep the desktop UI responsive during long brute-force runs and support cancelling an in-progress run.

## Non-goals

- Kernel-level CPU cycle counters or OS-specific profiler hooks.
- Distributed or multi-machine benchmark execution.

## Requirements

- **RUN-01:** Expose a Tauri command `start_benchmark(config: BenchmarkConfig)` where `BenchmarkConfig` specifies:
  - `start_n: usize` (default `10`)
  - `end_n: usize` (default `5010`)
  - `step_n: usize` (default `100`)
  - `mean: f64` and `std_dev: f64` for the normal distribution
  - `seed: Option<u64>`
  - `trials_per_size: usize` (default `1`, configurable if averaging multiple trials per `N` is desired)
- **RUN-02:** Execute the benchmark sweep on a background thread/async task so the Tauri main thread never blocks.
- **RUN-03:** For each input size `N`:
  - Generate the `Vec<i32>` of size `N` outside the timed section.
  - Clone or pass a shared immutable slice `&[i32]` (or fresh identical clone if the algorithm mutates in-place) to each implementation before starting the timer.
  - Measure `brute_force_ns: u128` (and `f64` milliseconds/microseconds) using `std::time::Instant::now()`.
  - Measure `optimized_ns: u128` (and `f64` milliseconds/microseconds) using `std::time::Instant::now()`.
  - Use `std::hint::black_box` on inputs and outputs to prevent the Rust compiler from optimizing away computation in release builds.
  - Compare `brute_output == optimized_output` and record `outputs_match: bool` plus a human-readable summary/preview of the output.
- **RUN-04:** Emit a Tauri event (`benchmark:progress`) after each size `N` completes, carrying:
  - `step_index: usize` and `total_steps: usize` (e.g., `1..=51`)
  - `n: usize`
  - `brute_force_duration_us: f64` (and raw nanoseconds)
  - `optimized_duration_us: f64` (and raw nanoseconds)
  - `speedup_ratio: f64` (`brute_force / optimized`)
  - `outputs_match: bool`
  - `brute_output_preview: String` and `optimized_output_preview: String`
- **RUN-05:** Expose a Tauri command `cancel_benchmark()` that sets an atomic cancellation flag checked between steps so a runaway brute-force run can be stopped cleanly.
- **RUN-06:** Emit `benchmark:complete` when all sizes finish (or `benchmark:cancelled` / `benchmark:error` if aborted or invalid parameters are given).

## Done when

- Calling `start_benchmark` from the frontend runs all 51 steps (`10, 110, ..., 5010`) in the background, emits progress events for each step, uses `black_box` to preserve timing fidelity in release mode, and returns matching output verification for every step.

## Open questions

- None.
