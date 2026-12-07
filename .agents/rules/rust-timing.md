---
paths:
  - "src-tauri/**"
---

When writing or modifying Rust code in `src-tauri/`:
- Keep all normal-distribution `Vec<i32>` input generation and input cloning outside the `std::time::Instant::now()` timed block.
- Wrap timed algorithm inputs and outputs in `std::hint::black_box` so release builds (`lto = true`, `opt-level = 3`) do not elide computations.
- Always compare `brute_output == optimized_output` for every tested input size `N` (`10..=5010`, step `100`).
- Execute multi-step benchmark sweeps off the Tauri main thread and support atomic cancellation between steps.
- Do not modify `src-tauri/capabilities/` or the bundle identifier in `src-tauri/tauri.conf.json` without explicit user permission.
