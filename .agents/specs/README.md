# Specifications

`dsa-final` is a Tauri 2 (Rust) + SvelteKit desktop application (Kind: `software`) for a Data Structures and Algorithms final project that benchmarks a brute-force implementation against an optimized implementation over normally distributed `Vec<i32>` inputs across sizes `N = 10` to `5010` (step `100`) and graphs the execution times.

1. [001-overview.md](001-overview.md) — Purpose, platform architecture, shared benchmarking rules, and scope.
2. [002-algorithm-and-input-engine.md](002-algorithm-and-input-engine.md) — Pluggable Rust trait for Brute Force vs. Optimized algorithms on `Vec<i32>`, output equivalence checking, and normal-distribution input generator.
3. [003-benchmark-runner.md](003-benchmark-runner.md) — High-resolution Rust timing harness, background execution, cancellation, and Tauri IPC event streaming across `N = 10..=5010`.
4. [004-visualization-and-export.md](004-visualization-and-export.md) — SvelteKit dashboard with interactive execution-time line chart, theoretical complexity overlays, log/linear toggle, live progress, correctness table, and CSV/JSON export.
