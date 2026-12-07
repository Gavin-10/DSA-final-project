---
name: update-benchmark-chart
description: Build or update the custom Svelte 5 SVG/Canvas execution-time line chart, complexity overlays, correctness table, or CSV/JSON export in src/ (serves 004-visualization-and-export).
---

# Update Benchmark Chart & Export UI

This skill updates the Svelte 5 visualization dashboard in `src/`, serving `.agents/specs/004-visualization-and-export.md`.

## Steps

1. **Check specifications and conventions**
   - Read `.agents/specs/004-visualization-and-export.md`.
   - Use Svelte 5 runes (`$state`, `$derived`, `$effect`, `$props`) and Tailwind CSS v4 utilities. Do not add third-party chart dependencies or legacy Svelte 4 stores.

2. **Maintain the custom SVG/Canvas chart**
   - Plot input size `N` (`10` to `5010`, step `100`) on the X-axis and execution time ($\mu\text{s}$ or $\text{ms}$) on the Y-axis.
   - Support toggling between **Linear** and **Logarithmic** Y-axis scales (clamp or offset zero/sub-microsecond values safely in log scale so `Math.log10` never produces `NaN` or `-Infinity`).
   - Compute normalized theoretical reference curves ($O(n)$, $O(n \log n)$, $O(n^2)$, $O(n^3)$) anchored to empirical data points via `$derived`.
   - Provide accessible hover tooltips showing `N`, Brute Force time, Optimized time, speedup ratio, and output match status.

3. **Maintain the data table and CSV/JSON export**
   - Keep the side-by-side output verification table synchronized with the streamed points.
   - Ensure CSV and JSON exports include run metadata (algorithm name, $\mu$, $\sigma$, seed, timestamp) and all measured rows.

4. **Verify**
   - Run `sh .agents/scripts/check.sh` to confirm zero `svelte-check` errors or warnings.
