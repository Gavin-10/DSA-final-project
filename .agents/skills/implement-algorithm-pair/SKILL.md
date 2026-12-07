---
name: implement-algorithm-pair
description: Add or swap a Brute Force vs. Optimized Rust algorithm implementation on Vec<i32> with normal-distribution equivalence tests (serves 002-algorithm-and-input-engine).
---

# Implement or Swap an Algorithm Pair

This skill implements or replaces the Brute Force and Optimized algorithm pair in `src-tauri/` following `.agents/specs/001-overview.md` and `.agents/specs/002-algorithm-and-input-engine.md`.

## Steps

1. **Inspect the algorithm trait and existing implementation**
   - Read `.agents/specs/002-algorithm-and-input-engine.md` and `src-tauri/src/lib.rs` (plus any algorithm module under `src-tauri/src/`).
   - Confirm the trait signature pairs `run_brute_force(input: &[i32]) -> Output` and `run_optimized(input: &[i32]) -> Output` where `Output: PartialEq + Debug + serde::Serialize`, along with metadata (`name`, `description`, `brute_force_complexity`, `optimized_complexity`).

2. **Implement both algorithms over `&[i32]`**
   - Ensure neither algorithm mutates shared state; if an algorithm sorts or mutates in-place, clone the input slice outside the timed region or inside a dedicated setup step as specified by `003-benchmark-runner.md`.
   - Use widened integer types (such as `i64` or `i128`) or saturating/checked arithmetic where sums or products of `i32` values drawn from $\mathcal{N}(\mu, \sigma^2)$ could overflow in debug or release mode.

3. **Write unit and property/equivalence tests**
   - Add tests verifying edge cases (empty or small vectors, negative values, duplicates, extremes) and generated normal-distribution vectors across sizes (`N = 10, 110, 210, ...`).
   - Assert `run_brute_force(&input) == run_optimized(&input)` for every generated vector.

4. **Verify**
   - Run `sh .agents/scripts/check.sh` and `sh .agents/scripts/bench-cli.sh` to confirm both debug correctness and release-mode timing behavior.
