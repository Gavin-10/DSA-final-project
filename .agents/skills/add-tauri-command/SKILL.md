---
name: add-tauri-command
description: Expose or update a Rust #[tauri::command] or IPC event in src-tauri and wire its TypeScript types and listeners in src/ (serves 003-benchmark-runner and 004-visualization-and-export).
---

# Add or Update a Tauri Command & IPC Event

This skill wires Tauri v2 commands and streaming events between `src-tauri/` and the Svelte 5 frontend in `src/`, serving `.agents/specs/003-benchmark-runner.md` and `.agents/specs/004-visualization-and-export.md`.

## Steps

1. **Define serializable payloads in Rust**
   - Derive `serde::Serialize` and `serde::Deserialize` (plus `Clone`, `Debug`) on request and event structs in `src-tauri/src/`.
   - Use explicit camelCase or consistent field names across Rust and TypeScript.

2. **Implement the command off the main thread for heavy work**
   - Annotate the function with `#[tauri::command]`.
   - For benchmark sweeps (`start_benchmark`), spawn background work and emit incremental progress via `app_handle.emit("benchmark:progress", payload)` and completion via `app_handle.emit("benchmark:complete", summary)`.
   - Wrap timed algorithm inputs and outputs in `std::hint::black_box` and time with `std::time::Instant::now()`.
   - Register the command in `tauri::generate_handler![...]` in `src-tauri/src/lib.rs`.

3. **Wire the TypeScript invocation and listener in Svelte 5**
   - Use `invoke` from `@tauri-apps/api/core` and `listen` from `@tauri-apps/api/event`.
   - Store streamed results in Svelte 5 `$state(...)` variables and clean up event listeners on component teardown or inside `$effect`.

4. **Verify**
   - Run `sh .agents/scripts/check.sh` to validate Rust compilation, Clippy lints, and SvelteKit TypeScript checks.
