//! Tauri library entrypoint, algorithm engine, benchmark runner, and IPC commands.
//!
//! Implements: OVR-01, OVR-02, OVR-06, RUN-01, RUN-02, RUN-04, RUN-05, RUN-06

pub mod algorithm;
pub mod generator;
pub mod min_heap;
pub mod runner;

use crate::runner::{
    BenchmarkCancelState, BenchmarkConfig, BenchmarkSummary, execute_benchmark_sweep,
};
use tauri::{AppHandle, Emitter, State};

/// Starts a background benchmark sweep across `config.start_n..=config.end_n` (step `config.step_n`),
/// streaming `benchmark:progress` events after each `N` and `benchmark:complete` (or `benchmark:cancelled` /
/// `benchmark:error`) when finished.
///
/// Also returns the final `BenchmarkSummary` directly when the background thread completes so the
/// frontend can either consume live events or await the command result.
///
/// Implements: OVR-06, RUN-01, RUN-02, RUN-04, RUN-06
#[tauri::command]
async fn start_benchmark(
    app: AppHandle,
    cancel_state: State<'_, BenchmarkCancelState>,
    config: BenchmarkConfig,
) -> Result<BenchmarkSummary, String> {
    config.validate()?;
    cancel_state.reset();
    let cancel_clone = cancel_state.inner().clone();
    let app_clone = app.clone();

    let join_result = tauri::async_runtime::spawn_blocking(move || {
        execute_benchmark_sweep(&config, &cancel_clone, |payload| {
            let _ = app_clone.emit("benchmark:progress", payload);
        })
    })
    .await
    .map_err(|e| format!("Background benchmark task panicked: {}", e))?;

    match join_result {
        Ok((_results, summary, was_cancelled)) => {
            if was_cancelled {
                let _ = app.emit("benchmark:cancelled", &summary);
            } else {
                let _ = app.emit("benchmark:complete", &summary);
            }
            Ok(summary)
        }
        Err(err) => {
            let _ = app.emit("benchmark:error", &err);
            Err(err)
        }
    }
}

/// Sets the atomic cancellation flag to halt an in-progress benchmark sweep between steps.
///
/// Implements: RUN-05
#[tauri::command]
fn cancel_benchmark(cancel_state: State<'_, BenchmarkCancelState>) -> Result<(), String> {
    cancel_state.cancel();
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(BenchmarkCancelState::new())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![start_benchmark, cancel_benchmark])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
