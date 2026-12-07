# 004. Visualization and Export

Status: draft
Depends on: 001-overview, 003-benchmark-runner

## Context

The SvelteKit frontend presents the benchmark controls, live execution progress, interactive performance chart comparing Brute Force vs. Optimized execution times across `N = 10..5010`, theoretical complexity overlays, side-by-side output correctness verification, and a raw data table with CSV/JSON export for the final DSA report.

## Goals

- Allow the user to trigger, monitor, and cancel benchmark runs and adjust normal distribution parameters ($\mu, \sigma$, optional seed) and input range defaults (`10` to `5010`, step `100`).
- Graph execution time vs. input size `N` interactively as data streams in from Rust.
- Provide theoretical complexity curve overlays and a linear/logarithmic scale toggle to visually demonstrate asymptotic behavior.
- Show output equivalence verification across all tested sizes and allow exporting measurements to CSV and JSON.

## Non-goals

- Multi-page navigation or complex account/settings screens.
- Server-side rendering (SvelteKit runs in SPA/static mode for Tauri).

## Requirements

- **VIS-01 (Control Panel):** Display configuration inputs pre-filled with the project defaults (`start_n = 10`, `end_n = 5010`, `step_n = 100`, configurable normal distribution `mean` and `std_dev`, optional `seed`) along with **Run Benchmark** and **Cancel** buttons.
- **VIS-02 (Live Progress):** Display a progress bar and status banner showing current `N`, completed steps out of `51` (e.g., `Step 24 / 51 (N = 2310)`), elapsed run time, and an overall correctness badge (`All 51/51 outputs match` or mismatch alert).
- **VIS-03 (Interactive Line Chart):** Plot Input Size `N` (`10` to `5010`) on the X-axis and Execution Time (auto-scaled or selectable $\mu\text{s}$ / $\text{ms}$) on the Y-axis with distinct series for:
  - **Brute Force** empirical execution times
  - **Optimized** empirical execution times
  - Hover tooltips showing exact `N`, brute-force time, optimized time, speedup factor, and output match status.
- **VIS-04 (Complexity Overlays & Scale Toggle):** Provide UI controls on the chart to:
  - Toggle the Y-axis between **Linear** and **Logarithmic** scale (so fast optimized curves remain visible alongside steep brute-force curves).
  - Toggle normalized theoretical reference curves (such as $O(n)$, $O(n \log n)$, $O(n^2)$, $O(n^3)$, or $O(2^n)$, scaled to fit the empirical data anchors) for visual asymptotic comparison.
- **VIS-05 (Correctness Verification & Data Table):** Render a scrollable table of all measured data points showing:
  - Input size `N`
  - Brute-force time ($\mu\text{s}$ / $\text{ms}$)
  - Optimized time ($\mu\text{s}$ / $\text{ms}$)
  - Speedup factor ($\times$)
  - Output verification status (`Match` / `Mismatch`) and side-by-side output values for inspection.
- **VIS-06 (CSV & JSON Export):** Provide **Export CSV** and **Export JSON** buttons that download or save the complete run dataset (including run metadata: algorithm name, $\mu$, $\sigma$, seed, timestamp, and all per-`N` measurements) for inclusion in the final project paper or slides.

## Done when

- Launching the app presents a clean dashboard where running the benchmark streams all 51 data points (`N = 10..=5010`, step `100`) onto the chart and table in real time.
- Users can toggle linear/log scales and theoretical complexity reference curves, verify side-by-side output equality for every `N`, and export the results to valid CSV and JSON files.

## Open questions

- **Chart library preference:** Which lightweight charting library (e.g., Chart.js, LayerChart/D3, uPlot, or custom SVG canvas) to install in `package.json` during implementation.
