# 001. Overview

Status: draft
Kind: software
Depends on: none

## Context

`dsa-final` is a desktop application built with Tauri 2 (Rust backend) and SvelteKit + TypeScript + Tailwind CSS v4 (frontend) for a Data Structures and Algorithms (DSA) course final project. It benchmarks a brute-force implementation against an optimized implementation of a chosen algorithm operating on `Vec<i32>` inputs across a spanning set of input sizes, measures execution durations in Rust, verifies output equivalence, and graphs the empirical performance curves in the frontend.

```mermaid
flowchart LR
  UI["SvelteKit Frontend"] -- "Invoke start_benchmark" --> IPC["Tauri IPC"]
  IPC --> Runner["Rust Benchmark Runner"]
  Runner --> Gen["Normal Distribution Generator (Vec<i32>)"]
  Gen --> BF["Brute Force Algorithm"]
  Gen --> OPT["Optimized Algorithm"]
  BF --> Verify["Timing & Output Equivalence"]
  OPT --> Verify
  Verify -- "Stream per-N events" --> UI
```

## Goals

- Provide a pluggable Rust architecture for running and comparing a brute-force algorithm and an optimized algorithm over identical `Vec<i32>` inputs.
- Measure execution times across input sizes from `N = 10` to `N = 5010` in increments of `100` (51 data points per run) using normally distributed random `i32` values.
- Verify that the brute-force and optimized implementations return identical outputs for every tested input vector.
- Visualize empirical execution durations interactively alongside theoretical complexity curves, live progress, a data table, and CSV/JSON export for the final course report and presentation.

## Non-goals

- User authentication, authorization, or multi-tenant accounts.
- Cloud deployment, remote servers, or external databases.
- Persistent historical database storage beyond in-memory state and local CSV/JSON file export.

## Requirements

- **OVR-01:** The application runs as a local desktop app using Tauri 2 (`src-tauri`, Rust 2024 edition) and SvelteKit 2 + Svelte 5 + Tailwind CSS v4 (`src`).
- **OVR-02:** All algorithm execution, random input generation, and high-resolution timing happen in the Rust backend so frontend rendering overhead never skews timing measurements.
- **OVR-03:** Benchmark runs default to input sizes starting at `N = 10`, ending at `N = 5010`, with a step increment of `100` (51 distinct sizes: `10, 110, 210, ..., 5010`).
- **OVR-04:** Each generated input for size `N` is a `Vec<i32>` of length `N` sampled from a normal distribution with configurable mean ($\mu$) and standard deviation ($\sigma$).
- **OVR-05:** Both the brute-force and optimized implementations receive an identical clone of the generated `Vec<i32>` for a given size `N` so comparisons and correctness checks are exact.
- **OVR-06:** Long-running benchmark sweeps execute off the main UI thread and stream per-size results to the frontend so the window remains responsive.

## Done when

- The Tauri application builds and launches cleanly via `npm run tauri dev` and `npm run tauri build`.
- A user can trigger a full benchmark sweep (`N = 10..=5010`, step `100`), watch progress stream live, verify output agreement between brute-force and optimized implementations, inspect the interactive chart and data table, and export the results to CSV or JSON.

## Open questions

- **Target algorithm:** The specific problem to implement in brute-force and optimized forms is not yet chosen. The backend must expose a clean Rust trait/interface so the chosen algorithm can be plugged in with minimal boilerplate.
- **Normal distribution parameters:** The exact mean ($\mu$) and standard deviation ($\sigma$) for generating plausible `i32` values are not yet finalized and must be configurable (with sensible defaults exposed in the UI and Rust config).
