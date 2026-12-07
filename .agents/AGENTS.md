# dsa-final

`dsa-final` is a Tauri 2 (Rust) and SvelteKit 2 (Svelte 5 + TypeScript + Tailwind CSS v4) desktop application for a Data Structures and Algorithms final project. It benchmarks a brute-force implementation against an optimized implementation over normally distributed `Vec<i32>` inputs across sizes `N = 10` to `5010` (in increments of `100`), verifies output equivalence in Rust, and graphs the empirical performance curves in the frontend.

**Kind:** `software`

## How to work here

- Verify all Rust and frontend changes by running `cargo test --manifest-path src-tauri/Cargo.toml`, `cargo clippy --manifest-path src-tauri/Cargo.toml`, and `npm run check` before marking work done.
- Keep all algorithm execution, random input generation, and high-resolution timing strictly inside the Rust backend (`src-tauri/`); never measure algorithm durations in JavaScript.
- Always assert output equivalence (`brute_output == optimized_output`) for every tested input vector `Vec<i32>` at every size `N`.
- Run benchmark sweeps off the Tauri main thread and stream incremental progress via Tauri events so the UI remains responsive and cancellable.
- Working files (downloads, drafts, test data) go in `.agents/scratch/`, which git ignores.

## Specifications

The specs in `.agents/specs/` (`.agents/specs/README.md` lists them) say what this project must do:

1. `001-overview.md` — Purpose, architecture, and shared benchmarking rules (`N = 10..=5010`, step `100`, normally distributed `Vec<i32>`).
2. `002-algorithm-and-input-engine.md` — Pluggable Rust trait pairing Brute Force and Optimized implementations on `Vec<i32>`, output equivalence checking, and normal-distribution generator ($\mu, \sigma$, optional seed).
3. `003-benchmark-runner.md` — High-resolution Rust timing harness (`std::time::Instant` + `std::hint::black_box`), background execution, cancellation, and Tauri IPC event streaming.
4. `004-visualization-and-export.md` — Svelte 5 dashboard with custom interactive SVG/Canvas line chart, linear/logarithmic scale toggle, theoretical complexity overlays, live progress, correctness table, and CSV/JSON export.

When a spec changes, revisit the skills with `/skills update` and the agents with `/agents update`.

## Stack & Commands

- **Frontend:** SvelteKit 2 (`@sveltejs/adapter-static` SPA mode), Svelte 5 (Runes), TypeScript ~6.0, Vite 8, Tailwind CSS v4 (`@tailwindcss/vite`), Custom Svelte 5 SVG/Canvas charting.
- **Backend:** Tauri 2, Rust (2024 edition), `serde` / `serde_json`.
- **Install frontend dependencies:** `npm install`
- **Run desktop app in development:** `npm run tauri dev`
- **Run frontend dev server only (port 1420):** `npm run dev`
- **Typecheck frontend (Svelte + TypeScript):** `npm run check`
- **Build frontend static bundle:** `npm run build`
- **Build desktop application bundle:** `npm run tauri build`
- **Check / lint Rust backend:** `cargo clippy --manifest-path src-tauri/Cargo.toml`
- **Run all Rust unit tests:** `cargo test --manifest-path src-tauri/Cargo.toml`
- **Run a single Rust test:** `cargo test --manifest-path src-tauri/Cargo.toml <test_name>`

## Scripts

- `.agents/scripts/check.sh` — Runs `npm run check`, `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`, and `cargo test --manifest-path src-tauri/Cargo.toml`. Run with `sh .agents/scripts/check.sh`.
- `.agents/scripts/bench-cli.sh` — Runs Rust algorithm equivalence and timing tests in `--release` mode (with LTO and `opt-level = 3`). Run with `sh .agents/scripts/bench-cli.sh [test_filter]`.
- `.agents/scripts/build-release.sh` — Runs `.agents/scripts/check.sh` and builds the desktop production bundle via `npm run tauri build`. Run with `sh .agents/scripts/build-release.sh`.

## Layout

- `src/` — SvelteKit frontend source
  - `src/routes/+layout.ts` — Static SPA layout config (`ssr = false`)
  - `src/routes/+page.svelte` — Main benchmark dashboard view
- `static/` — Static frontend assets
- `src-tauri/` — Tauri 2 Rust crate (`dsa-final` / `dsa_final_lib`)
  - `src-tauri/src/lib.rs` — Tauri library entrypoint, commands, algorithm engine, and benchmark runner
  - `src-tauri/src/main.rs` — Binary entrypoint calling `dsa_final_lib::run()`
  - `src-tauri/tauri.conf.json` — Tauri window, build, and bundle configuration
  - `src-tauri/capabilities/` — Tauri v2 security capability permissions
- `.agents/` — Agent harness
  - `.agents/specs/` — Project specifications (`001` through `004`)
  - `.agents/skills/` — Repeatable project procedures (`SKILL.md`)
  - `.agents/scripts/` — Versioned support scripts called by skills and agents
  - `.agents/agents/` — Project-specific specialist agents
  - `.agents/rules/` & `.agents/guardrails/` — Project validation rules and safety guardrails
  - `.agents/workers/` — Scheduled or background harness jobs
  - `.agents/scratch/` — Git-ignored scratch folder for temporary working files

## Conventions

- **Svelte 5 Runes only:** Use `$state`, `$derived`, `$effect`, and `$props` in `.svelte` and `.svelte.ts` files. Do not use legacy Svelte 4 `export let`, `$:`, or `writable` stores.
- **Custom SVG/Canvas Charting:** Implement the execution-time line chart (`004-visualization-and-export`) as a dependency-free Svelte 5 SVG/Canvas component supporting linear/logarithmic Y-axis scales, hover tooltips, and theoretical complexity overlays.
- **Timing discipline:** Generate the `Vec<i32>` input outside the timed section, pass identical slices/clones to both Brute Force and Optimized functions, wrap inputs and outputs in `std::hint::black_box`, and measure elapsed duration with `std::time::Instant::now()`.
- **Pluggable algorithm trait:** Keep the brute-force vs. optimized algorithm behind the trait defined in `002-algorithm-and-input-engine.md` so the final chosen DSA algorithm can be swapped cleanly.

## Boundaries (Never Do)

- Never run benchmark sweeps synchronously on the Tauri main thread or time algorithms in the frontend.
- Never omit `std::hint::black_box` around timed algorithm calls in Rust (release builds with LTO enabled in `src-tauri/Cargo.toml` will otherwise elide dead computations).
- Never modify `src-tauri/capabilities/` or the bundle identifier (`com.gavinmcguinness.dsa-final`) in `src-tauri/tauri.conf.json` without asking the user.
- Never commit secrets, `.env` files, or build artifacts (`node_modules/`, `build/`, `.svelte-kit/`, `src-tauri/target/`).

## Gotchas

- `src-tauri/Cargo.toml` sets `lto = true`, `codegen-units = 1`, and `opt-level = 3` for `[profile.release]`. Note that `cargo test` runs in dev profile by default; for realistic timing comparisons during CLI testing, use `--release`.
- Vite runs on strict port `1420` (`http://localhost:1420`) as expected by `src-tauri/tauri.conf.json`.
- SSR is disabled because Tauri serves the SvelteKit app as a static SPA with `fallback: "index.html"`.

@EXPERIENCE.md
