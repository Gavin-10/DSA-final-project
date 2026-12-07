<script lang="ts">
  import type { BenchmarkProgressPayload } from "$lib/types/benchmark";

  interface Props {
    points: BenchmarkProgressPayload[];
  }

  let { points }: Props = $props();

  let runtimeStats = $derived.by(() => {
    if (points.length === 0) return null;

    let bruteMin = points[0];
    let bruteMax = points[0];
    let optMin = points[0];
    let optMax = points[0];

    for (const p of points) {
      if (p.brute_force_duration_us < bruteMin.brute_force_duration_us) {
        bruteMin = p;
      }
      if (p.brute_force_duration_us > bruteMax.brute_force_duration_us) {
        bruteMax = p;
      }
      if (p.optimized_duration_us < optMin.optimized_duration_us) {
        optMin = p;
      }
      if (p.optimized_duration_us > optMax.optimized_duration_us) {
        optMax = p;
      }
    }

    return {
      bruteMin,
      bruteMax,
      optMin,
      optMax,
    };
  });

  function formatDuration(us: number): string {
    if (us >= 1000) {
      return `${(us / 1000).toFixed(3)} ms`;
    }
    return `${us.toFixed(2)} µs`;
  }
</script>

<section
  class="rounded-2xl border border-slate-800 bg-slate-900/80 p-6 shadow-lg backdrop-blur"
  aria-label="Minimum and Maximum Function Runtimes"
>
  <div class="border-b border-slate-800 pb-4">
    <h3 class="text-base font-semibold text-slate-100">
      Function Runtime Extremes (Minimum &amp; Maximum)
    </h3>
    <p class="text-xs text-slate-400">
      Minimum and maximum measured execution durations for Brute Force and Optimized functions across tested input sizes
    </p>
  </div>

  {#if !runtimeStats}
    <div
      class="mt-4 rounded-xl border border-slate-800/90 bg-slate-950/60 px-4 py-10 text-center text-sm text-slate-500"
    >
      No measurements streamed yet. Press "Begin Visualization" to view minimum and maximum runtimes.
    </div>
  {:else}
    <div class="mt-4 grid grid-cols-1 gap-4 sm:grid-cols-2">
      <!-- Brute Force Min / Max Card -->
      <div class="rounded-xl border border-rose-500/25 bg-slate-950/70 p-5">
        <div class="mb-3 flex items-center justify-between">
          <span class="text-xs font-bold tracking-wider text-rose-400 uppercase">
            Brute Force Function
          </span>
          <span class="font-mono text-xs text-slate-400">
            {points.length} sample{points.length === 1 ? "" : "s"}
          </span>
        </div>

        <div class="grid grid-cols-2 gap-3">
          <div class="rounded-lg border border-slate-800/80 bg-slate-900/70 p-3.5">
            <div class="text-[11px] font-medium tracking-wide text-slate-400 uppercase">
              Minimum Runtime
            </div>
            <div class="mt-1 font-mono text-lg font-bold text-rose-300">
              {formatDuration(runtimeStats.bruteMin.brute_force_duration_us)}
            </div>
            <div class="mt-0.5 font-mono text-xs text-slate-500">
              at N = {runtimeStats.bruteMin.n.toLocaleString()}
            </div>
          </div>

          <div class="rounded-lg border border-slate-800/80 bg-slate-900/70 p-3.5">
            <div class="text-[11px] font-medium tracking-wide text-slate-400 uppercase">
              Maximum Runtime
            </div>
            <div class="mt-1 font-mono text-lg font-bold text-rose-300">
              {formatDuration(runtimeStats.bruteMax.brute_force_duration_us)}
            </div>
            <div class="mt-0.5 font-mono text-xs text-slate-500">
              at N = {runtimeStats.bruteMax.n.toLocaleString()}
            </div>
          </div>
        </div>
      </div>

      <!-- Optimized Min / Max Card -->
      <div class="rounded-xl border border-sky-500/25 bg-slate-950/70 p-5">
        <div class="mb-3 flex items-center justify-between">
          <span class="text-xs font-bold tracking-wider text-sky-400 uppercase">
            Optimized Function
          </span>
          <span class="font-mono text-xs text-slate-400">
            {points.length} sample{points.length === 1 ? "" : "s"}
          </span>
        </div>

        <div class="grid grid-cols-2 gap-3">
          <div class="rounded-lg border border-slate-800/80 bg-slate-900/70 p-3.5">
            <div class="text-[11px] font-medium tracking-wide text-slate-400 uppercase">
              Minimum Runtime
            </div>
            <div class="mt-1 font-mono text-lg font-bold text-sky-300">
              {formatDuration(runtimeStats.optMin.optimized_duration_us)}
            </div>
            <div class="mt-0.5 font-mono text-xs text-slate-500">
              at N = {runtimeStats.optMin.n.toLocaleString()}
            </div>
          </div>

          <div class="rounded-lg border border-slate-800/80 bg-slate-900/70 p-3.5">
            <div class="text-[11px] font-medium tracking-wide text-slate-400 uppercase">
              Maximum Runtime
            </div>
            <div class="mt-1 font-mono text-lg font-bold text-sky-300">
              {formatDuration(runtimeStats.optMax.optimized_duration_us)}
            </div>
            <div class="mt-0.5 font-mono text-xs text-slate-500">
              at N = {runtimeStats.optMax.n.toLocaleString()}
            </div>
          </div>
        </div>
      </div>
    </div>
  {/if}
</section>
