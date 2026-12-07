<script lang="ts">
  // Implements: OVR-01, VIS-01, VIS-02, VIS-03, VIS-04, VIS-05, VIS-06
  import { invoke } from "@tauri-apps/api/core";
  import { listen, type UnlistenFn } from "@tauri-apps/api/event";
  import BenchmarkChart from "$lib/components/BenchmarkChart.svelte";
  import ParameterControls from "$lib/components/ParameterControls.svelte";
  import ProgressFeed from "$lib/components/ProgressFeed.svelte";
  import VerificationTable from "$lib/components/VerificationTable.svelte";
  import type {
    BenchmarkConfig,
    BenchmarkProgressPayload,
    BenchmarkStatus,
    BenchmarkSummary,
  } from "$lib/types/benchmark";

  let config = $state<BenchmarkConfig>({
    start_n: 10,
    end_n: 5010,
    step_n: 100,
    mean: 600.0,
    std_dev: 180.0,
    seed: 42,
    trials_per_size: 1,
  });

  let status = $state<BenchmarkStatus>("idle");
  let points = $state<BenchmarkProgressPayload[]>([]);
  let elapsedMs = $state<number>(0);
  let errorMessage = $state<string | null>(null);
  let algorithmName = $state<string>(
    "Task 3: Greedy Waiting-Ride Driver Assignment (Linear Scan vs. Min-Heap)"
  );
  let bruteForceComplexity = $state<string>("O(W · D) ≈ O(n²)");
  let optimizedComplexity = $state<string>("O(W log D) ≈ O(n log n)");

  let expectedTotalSteps = $derived(
    Math.max(1, Math.floor((config.end_n - config.start_n) / Math.max(1, config.step_n)) + 1)
  );

  let stepIndex = $derived(points.length);
  let currentN = $derived(points.length > 0 ? points[points.length - 1].n : null);
  let mismatchCount = $derived(points.filter((p) => !p.outputs_match).length);
  let allOutputsMatch = $derived(mismatchCount === 0);

  let latestPoint = $derived(points.length > 0 ? points[points.length - 1] : null);
  let isVisualized = $derived(
    status !== "running" && (points.length > 0 || status === "complete" || status === "cancelled")
  );
  let peakSpeedup = $derived.by(() => {
    if (points.length === 0) return null;
    let best = 0;
    for (const p of points) {
      if (p.speedup_ratio > best) best = p.speedup_ratio;
    }
    return best;
  });

  $effect(() => {
    let unlistenProgress: UnlistenFn | null = null;
    let unlistenComplete: UnlistenFn | null = null;
    let unlistenCancelled: UnlistenFn | null = null;
    let unlistenError: UnlistenFn | null = null;

    async function setupListeners() {
      try {
        unlistenProgress = await listen<BenchmarkProgressPayload>(
          "benchmark:progress",
          (event) => {
            const payload = event.payload;
            points = [...points, payload];
          }
        );

        unlistenComplete = await listen<BenchmarkSummary>(
          "benchmark:complete",
          (event) => {
            status = "complete";
            if (event.payload?.total_elapsed_ms) {
              elapsedMs = event.payload.total_elapsed_ms;
            }
            if (event.payload?.algorithm_name) {
              algorithmName = event.payload.algorithm_name;
            }
            if (event.payload?.brute_force_complexity) {
              bruteForceComplexity = event.payload.brute_force_complexity;
            }
            if (event.payload?.optimized_complexity) {
              optimizedComplexity = event.payload.optimized_complexity;
            }
          }
        );

        unlistenCancelled = await listen("benchmark:cancelled", () => {
          status = "cancelled";
        });

        unlistenError = await listen<string>("benchmark:error", (event) => {
          status = "error";
          errorMessage = event.payload || "Benchmark execution failed in Rust backend.";
        });
      } catch {
        // Running in browser dev server outside Tauri window
      }
    }

    setupListeners();

    return () => {
      unlistenProgress?.();
      unlistenComplete?.();
      unlistenCancelled?.();
      unlistenError?.();
    };
  });

  async function beginVisualization() {
    points = [];
    errorMessage = null;
    elapsedMs = 0;
    status = "running";

    try {
      const summary = await invoke<BenchmarkSummary>("start_benchmark", { config });
      if (summary) {
        if (summary.total_elapsed_ms) elapsedMs = summary.total_elapsed_ms;
        if (summary.algorithm_name) algorithmName = summary.algorithm_name;
        if (summary.brute_force_complexity) bruteForceComplexity = summary.brute_force_complexity;
        if (summary.optimized_complexity) optimizedComplexity = summary.optimized_complexity;
        if (status === "running") {
          status = summary.completed_steps < summary.total_steps ? "cancelled" : "complete";
        }
      }
    } catch (err) {
      status = "error";
      errorMessage =
        err instanceof Error
          ? err.message
          : typeof err === "string"
            ? err
            : "Rust command 'start_benchmark' could not be invoked (ensure the Tauri desktop host is running).";
    }
  }

  async function cancelVisualization() {
    try {
      await invoke("cancel_benchmark");
      status = "cancelled";
    } catch (err) {
      errorMessage =
        err instanceof Error ? err.message : "Unable to cancel benchmark run.";
    }
  }

  function resetVisualization() {
    points = [];
    errorMessage = null;
    elapsedMs = 0;
    status = "idle";
  }
</script>

<svelte:head>
  <title>DSA Final — Queue Wait ETA Projection Benchmark</title>
</svelte:head>

<div class="min-h-screen bg-slate-950 text-slate-100 selection:bg-sky-500/30">
  <main class="mx-auto max-w-6xl space-y-8 px-6 py-10">
    <!-- 1. Task Description Segment -->
    <header
      class="rounded-3xl border border-slate-800/90 bg-slate-900 p-8 text-left shadow-2xl"
    >
      <div class="mx-auto max-w-4xl">
        <div
          class="mb-3 inline-flex items-center gap-2 rounded-full border border-sky-500/30 bg-sky-500/10 px-3.5 py-1 text-xs font-semibold tracking-wide text-sky-300 uppercase"
        >
          <span>Data Structures &amp; Algorithms Final Project • Greedy Algorithms Showcase</span>
        </div>

        <h1 class="text-3xl font-bold tracking-tight text-white sm:text-4xl">
          Ride-Dispatch Queue Wait ETA Projection
        </h1>

        <p class="mt-4 text-sm leading-relaxed text-slate-300 sm:text-base">
          <strong class="text-white">Full Problem Overview:</strong> In a ride-hailing dispatch system, when waiting ride requests accumulate in a FIFO queue, the platform must project when each queued ride will start and finish as on-duty drivers complete trips and pick up the next passenger. End-to-end dispatch ETA projection decomposes into <strong class="text-white">three sequential tasks</strong>:
        </p>

        <!-- Breakdown of the Three Tasks -->
        <div class="mt-5 grid grid-cols-1 gap-3 text-left md:grid-cols-3">
          <div class="rounded-2xl border border-slate-800 bg-slate-950/60 p-4">
            <div class="flex items-center justify-between">
              <span class="text-xs font-bold tracking-wider text-slate-400 uppercase">
                Task 1 • Input Setup
              </span>
              <span class="rounded bg-slate-800 px-2 py-0.5 text-[10px] font-medium text-slate-400">
                Generator
              </span>
            </div>
            <h2 class="mt-1.5 text-sm font-semibold text-slate-200">
              1. Trip Duration Modeling
            </h2>
            <p class="mt-1.5 text-xs leading-relaxed text-slate-400">
              Computes ride travel durations between pickup and dropoff points. In our benchmark, the simplified generator directly samples ride durations (in seconds) from a normal distribution
              <code class="rounded bg-slate-800 px-1 py-0.5 font-mono text-slate-300">N(μ = 600s, σ = 180s)</code>
              into a <code class="rounded bg-slate-800 px-1 py-0.5 font-mono text-slate-300">Vec&lt;i32&gt;</code> of size <code class="font-mono text-slate-300">N</code>.
            </p>
          </div>

          <div class="rounded-2xl border border-slate-800 bg-slate-950/60 p-4">
            <div class="flex items-center justify-between">
              <span class="text-xs font-bold tracking-wider text-slate-400 uppercase">
                Task 2 • Fleet State
              </span>
              <span class="rounded bg-slate-800 px-2 py-0.5 text-[10px] font-medium text-slate-400">
                Pre-Initialized
              </span>
            </div>
            <h2 class="mt-1.5 text-sm font-semibold text-slate-200">
              2. Active Ride Synchronization
            </h2>
            <p class="mt-1.5 text-xs leading-relaxed text-slate-400">
              Orders already-active rides (<code class="font-mono text-slate-300">en route</code>, <code class="font-mono text-slate-300">arrived</code>, <code class="font-mono text-slate-300">accepted</code>) by lifecycle stage to establish each on-duty driver's initial availability timestamp (<code class="font-mono text-slate-300">free_at</code>) before waiting rides are assigned.
            </p>
          </div>

          <div class="rounded-2xl border border-sky-500/50 bg-sky-500/10 p-4 shadow-md">
            <div class="flex items-center justify-between">
              <span class="text-xs font-bold tracking-wider text-sky-300 uppercase">
                Task 3 • Our Focus
              </span>
              <span class="rounded bg-sky-500/25 px-2 py-0.5 text-[10px] font-semibold text-sky-200">
                Greedy Showcase
              </span>
            </div>
            <h2 class="mt-1.5 text-sm font-semibold text-white">
              3. Greedy Driver Assignment
            </h2>
            <p class="mt-1.5 text-xs leading-relaxed text-slate-200">
              Processes <code class="font-mono text-sky-200">N</code> waiting rides across <code class="font-mono text-sky-200">D = ⌊N/2⌋</code> drivers. At each step, makes the locally optimal <strong>greedy choice</strong>: assign the ride to the driver with the minimum <code class="font-mono text-sky-200">free_at</code> time, then advance <code class="font-mono text-sky-200">free_at += duration</code>.
            </p>
          </div>
        </div>

        <!-- Focused Task 3 Explanation & Algorithm Comparison Cards -->
        <div class="mt-5 rounded-2xl border border-slate-800 bg-slate-950/50 p-4">
          <p class="text-xs leading-relaxed text-slate-300">
            <strong class="text-sky-300">Why We Focus on Task 3 (Greedy Algorithm):</strong>
            Isolating Task 3 highlights the core greedy scheduling bottleneck: repeatedly selecting the earliest available driver across
            <code class="rounded bg-slate-800 px-1.5 py-0.5 font-mono text-xs text-sky-300">N = 10..5010</code>
            (step <code class="rounded bg-slate-800 px-1.5 py-0.5 font-mono text-xs text-sky-300">100</code>). Both implementations execute the exact same greedy policy and produce identical driver assignments, differing only in the data structure used to find the minimum <code class="font-mono text-slate-200">free_at</code> driver:
          </p>

          <div class="mt-3.5 grid grid-cols-1 gap-4 text-left sm:grid-cols-2">
            <div class="rounded-2xl border border-rose-500/25 bg-slate-950/75 p-4">
              <div class="flex items-center justify-between">
                <span class="text-xs font-bold tracking-wider text-rose-400 uppercase">
                  Brute Force (Linear Vec Scan)
                </span>
                <span class="rounded-md bg-rose-500/15 px-2 py-0.5 font-mono text-xs font-semibold text-rose-300">
                  {bruteForceComplexity}
                </span>
              </div>
              <p class="mt-2 text-xs leading-relaxed text-slate-300">
                Stores driver availability in an unsorted <code class="font-mono text-rose-300">Vec&lt;i64&gt;</code> of length <code class="font-mono text-slate-200">D</code>. For each waiting ride in the FIFO queue, linearly scans all <code class="font-mono text-rose-300">O(D)</code> drivers to find the minimum <code class="font-mono text-slate-200">free_at</code> (tie-broken by lowest <code class="font-mono text-slate-200">driver_id</code>) and updates that driver's completion time in place.
              </p>
            </div>

            <div class="rounded-2xl border border-sky-500/25 bg-slate-950/75 p-4">
              <div class="flex items-center justify-between">
                <span class="text-xs font-bold tracking-wider text-sky-400 uppercase">
                  Optimized (Min-Heap Priority Queue)
                </span>
                <span class="rounded-md bg-sky-500/15 px-2 py-0.5 font-mono text-xs font-semibold text-sky-300">
                  {optimizedComplexity}
                </span>
              </div>
              <p class="mt-2 text-xs leading-relaxed text-slate-300">
                Stores all <code class="font-mono text-slate-200">D</code> drivers in a single <strong>Min-Heap Priority Queue</strong> (<code class="font-mono text-sky-300">BinaryHeap&lt;DriverHeapEntry&gt;</code>) ordered by <code class="font-mono text-slate-200">(free_at, driver_id)</code>. For each waiting ride, inspects the earliest available driver at the heap root in <code class="font-mono text-sky-300">O(1)</code> and sifts their updated <code class="font-mono text-slate-200">free_at</code> down the heap in <code class="font-mono text-sky-300">O(log D)</code>.
              </p>
            </div>
          </div>
        </div>

        <!-- 2. Large 'Begin Visualization' Action Button -->
        <div class="mt-7 flex flex-col items-center justify-center gap-3">
          <div class="flex flex-wrap items-center justify-center gap-4">
            <button
              type="button"
              onclick={isVisualized ? resetVisualization : beginVisualization}
              disabled={status === "running"}
              class="group relative inline-flex cursor-pointer items-center justify-center gap-3 rounded-2xl border-2 border-[#388af3] px-10 py-4 text-lg font-bold transition duration-200 hover:scale-[1.01] active:scale-[0.99] disabled:cursor-not-allowed disabled:opacity-50 {isVisualized
                ? 'bg-transparent text-[#388af3] hover:bg-[#388af3]/10'
                : 'bg-[#388af3] text-white shadow-lg shadow-[#388af3]/25 hover:border-[#4796f6] hover:bg-[#4796f6] hover:shadow-xl hover:shadow-[#388af3]/35'}"
            >
              <span>{isVisualized ? "Reset" : "Begin Visualization"}</span>
            </button>

            {#if status === "running"}
              <button
                type="button"
                onclick={cancelVisualization}
                class="inline-flex cursor-pointer items-center justify-center rounded-2xl border border-rose-500/40 bg-rose-500/15 px-6 py-4 text-sm font-semibold text-rose-300 transition hover:bg-rose-500/25"
              >
                Cancel Run
              </button>
            {/if}
          </div>

          <ParameterControls
            {config}
            disabled={status === "running"}
            onUpdate={(next) => (config = next)}
          />
        </div>
      </div>
    </header>

    <!-- 3. Live Visualization Feeds Section -->
    <section class="space-y-6" aria-label="Live Visualization Feeds">
      <div class="flex flex-wrap items-center justify-between gap-2 border-b border-slate-800/80 pb-3">
        <div>
          <h2 class="text-lg font-bold tracking-tight text-slate-100">
            Live Visualization Feeds — {algorithmName}
          </h2>
          <p class="text-xs text-slate-400">
            Real-time Tauri IPC telemetry stream for N = {config.start_n}..{config.end_n} (step {config.step_n})
          </p>
        </div>

        {#if latestPoint}
          <div class="flex flex-wrap items-center gap-3 font-mono text-xs">
            <span class="rounded-lg border border-slate-800 bg-slate-900 px-3 py-1.5 text-slate-300">
              Latest N: <strong class="text-white">{latestPoint.n}</strong>
            </span>
            <span class="rounded-lg border border-slate-800 bg-slate-900 px-3 py-1.5 text-rose-300">
              Brute: <strong>{latestPoint.brute_force_duration_us.toFixed(1)} µs</strong>
            </span>
            <span class="rounded-lg border border-slate-800 bg-slate-900 px-3 py-1.5 text-sky-300">
              Opt (Heap): <strong>{latestPoint.optimized_duration_us.toFixed(1)} µs</strong>
            </span>
            {#if peakSpeedup !== null}
              <span class="rounded-lg border border-emerald-500/30 bg-emerald-500/10 px-3 py-1.5 text-emerald-300">
                Peak Speedup: <strong>{peakSpeedup.toFixed(2)}×</strong>
              </span>
            {/if}
          </div>
        {/if}
      </div>

      <!-- Feed Component 1: Progress & Output Equivalence Banner -->
      <ProgressFeed
        {status}
        {stepIndex}
        totalSteps={expectedTotalSteps}
        {currentN}
        {elapsedMs}
        {allOutputsMatch}
        {mismatchCount}
        {config}
        {errorMessage}
      />

      <!-- Feed Component 2: Interactive SVG Line Chart with Scale & Complexity Overlays -->
      <BenchmarkChart
        {points}
        {status}
        minN={config.start_n}
        maxN={config.end_n}
      />

      <!-- Feed Component 3: Minimum & Maximum Function Runtimes -->
      <VerificationTable {points} />
    </section>
  </main>
</div>
