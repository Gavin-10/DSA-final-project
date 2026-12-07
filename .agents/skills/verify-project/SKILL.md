---
name: verify-project
description: Run the complete verification suite across Rust and SvelteKit before completing a task or building a release (serves 001-overview through 004-visualization-and-export).
---

# Verify Project

This skill runs the project's full verification suite across the SvelteKit frontend and Tauri Rust backend.

## Steps

1. **Run static checks and unit tests**
   - Run `sh .agents/scripts/check.sh` to execute:
     - `npm run check` (`svelte-kit sync && svelte-check --tsconfig ./tsconfig.json`)
     - `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`
     - `cargo test --manifest-path src-tauri/Cargo.toml`

2. **Run release-mode benchmark sanity check**
   - Run `sh .agents/scripts/bench-cli.sh` to verify that release optimizations (`lto = true`, `opt-level = 3`) preserve output equivalence and realistic timing measurements with `std::hint::black_box`.

3. **Fix any warnings or failures**
   - Do not mark work complete until all checks pass with zero errors.
