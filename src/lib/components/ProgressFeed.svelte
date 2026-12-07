<script lang="ts">
  import type { BenchmarkConfig, BenchmarkStatus } from "$lib/types/benchmark";

  interface Props {
    status: BenchmarkStatus;
    stepIndex: number;
    totalSteps: number;
    currentN: number | null;
    elapsedMs: number;
    allOutputsMatch: boolean;
    mismatchCount: number;
    config: BenchmarkConfig;
    errorMessage?: string | null;
  }

  let {
    status,
    stepIndex,
    totalSteps,
    currentN,
    elapsedMs,
    allOutputsMatch,
    mismatchCount,
    config,
    errorMessage = null,
  }: Props = $props();

  let progressPercent = $derived(
    totalSteps > 0 ? Math.min(100, Math.round((stepIndex / totalSteps) * 100)) : 0
  );

  let statusLabel = $derived.by(() => {
    switch (status) {
      case "idle":
        return "Ready to begin benchmark sweep";
      case "running":
        return currentN !== null
          ? `Streaming live feed — Step ${stepIndex} / ${totalSteps} (N = ${currentN.toLocaleString()})`
          : "Initializing benchmark sweep...";
      case "complete":
        return `Sweep complete — ${stepIndex} / ${totalSteps} data points collected`;
      case "cancelled":
        return `Sweep cancelled at Step ${stepIndex} / ${totalSteps}`;
      case "error":
        return errorMessage || "Benchmark encountered an error";
    }
  });

  function formatElapsed(ms: number): string {
    if (ms < 1000) return `${ms.toFixed(0)} ms`;
    return `${(ms / 1000).toFixed(2)} s`;
  }
</script>

<section
  class="rounded-2xl border border-slate-800 bg-slate-900/80 p-5 shadow-lg backdrop-blur"
  aria-label="Live Benchmark Progress"
>
  <div class="flex flex-wrap items-center justify-between gap-4">
    <div class="flex items-center gap-3">
      <span
        class="inline-flex h-3 w-3 rounded-full {status === 'running'
          ? 'animate-ping bg-sky-400'
          : status === 'complete'
            ? 'bg-emerald-400'
            : status === 'error'
              ? 'bg-rose-500'
              : status === 'cancelled'
                ? 'bg-amber-400'
                : 'bg-slate-500'}"
      ></span>
      <div>
        <h3 class="text-sm font-semibold tracking-wide text-slate-200 uppercase">
          Live Execution Feed
        </h3>
        <p class="text-sm text-slate-400">{statusLabel}</p>
      </div>
    </div>

    <div class="flex flex-wrap items-center gap-3 text-xs">
      <div class="rounded-lg border border-slate-800 bg-slate-950/70 px-3 py-1.5 text-slate-300">
        <span class="text-slate-500">Range:</span>
        <span class="font-mono font-medium text-slate-200">
          N = {config.start_n}..{config.end_n} (step {config.step_n})
        </span>
      </div>

      <div class="rounded-lg border border-slate-800 bg-slate-950/70 px-3 py-1.5 text-slate-300">
        <span class="text-slate-500">Normal Dist:</span>
        <span class="font-mono font-medium text-slate-200">
          μ={config.mean}, σ={config.std_dev}
        </span>
      </div>

      <div class="rounded-lg border border-slate-800 bg-slate-950/70 px-3 py-1.5 text-slate-300">
        <span class="text-slate-500">Elapsed:</span>
        <span class="font-mono font-medium text-slate-200">{formatElapsed(elapsedMs)}</span>
      </div>

      {#if stepIndex > 0}
        {#if allOutputsMatch}
          <span
            class="inline-flex items-center gap-1.5 rounded-full border border-emerald-500/30 bg-emerald-500/10 px-3 py-1 font-medium text-emerald-300"
          >
            <span class="h-1.5 w-1.5 rounded-full bg-emerald-400"></span>
            All {stepIndex}/{totalSteps} outputs match
          </span>
        {:else}
          <span
            class="inline-flex items-center gap-1.5 rounded-full border border-rose-500/40 bg-rose-500/15 px-3 py-1 font-medium text-rose-300"
          >
            <span class="h-1.5 w-1.5 rounded-full bg-rose-400"></span>
            {mismatchCount} output mismatch{mismatchCount === 1 ? "" : "es"} detected
          </span>
        {/if}
      {/if}
    </div>
  </div>

  <div class="mt-4">
    <div class="mb-1.5 flex items-center justify-between text-xs text-slate-400">
      <span class="font-mono">
        Step {stepIndex} of {totalSteps}
        {#if currentN !== null}
          • Current Size N = {currentN.toLocaleString()}
        {/if}
      </span>
      <span class="font-mono font-semibold text-[#388af3]">{progressPercent}%</span>
    </div>
    <div class="h-2.5 w-full overflow-hidden rounded-full bg-slate-800">
      <div
        class="h-full rounded-full bg-[#388af3] transition-all duration-200"
        style="width: {progressPercent}%"
      ></div>
    </div>
  </div>
</section>
