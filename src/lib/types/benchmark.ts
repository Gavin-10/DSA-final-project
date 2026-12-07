export type ScaleMode = "linear" | "log";

export type ComplexityCurveId = "O(n)" | "O(n log n)" | "O(n^2)" | "O(n^3)";

export type BenchmarkStatus = "idle" | "running" | "complete" | "cancelled" | "error";

export interface BenchmarkConfig {
  start_n: number;
  end_n: number;
  step_n: number;
  mean: number;
  std_dev: number;
  seed: number | null;
  trials_per_size: number;
}

export interface BenchmarkProgressPayload {
  step_index: number;
  total_steps: number;
  n: number;
  brute_force_ns: number;
  brute_force_duration_us: number;
  optimized_ns: number;
  optimized_duration_us: number;
  speedup_ratio: number;
  outputs_match: boolean;
  brute_output_preview: string;
  optimized_output_preview: string;
}

export interface BenchmarkSummary {
  algorithm_name: string;
  algorithm_description: string;
  brute_force_complexity: string;
  optimized_complexity: string;
  total_steps: number;
  completed_steps: number;
  all_outputs_match: boolean;
  total_elapsed_ms: number;
}
