<script lang="ts">
  import type { BenchmarkConfig } from "$lib/types/benchmark";

  interface Props {
    config: BenchmarkConfig;
    disabled?: boolean;
    onUpdate: (next: BenchmarkConfig) => void;
  }

  let { config, disabled = false, onUpdate }: Props = $props();

  let isOpen = $state(false);

  function updateField<K extends keyof BenchmarkConfig>(key: K, value: BenchmarkConfig[K]) {
    onUpdate({
      ...config,
      [key]: value,
    });
  }

  function handleSeedChange(raw: string) {
    const trimmed = raw.trim();
    if (trimmed === "") {
      updateField("seed", null);
      return;
    }
    const parsed = Number.parseInt(trimmed, 10);
    if (!Number.isNaN(parsed) && parsed >= 0) {
      updateField("seed", parsed);
    }
  }
</script>

<div class="mx-auto mt-4 max-w-2xl">
  <button
    type="button"
    onclick={() => (isOpen = !isOpen)}
    class="inline-flex items-center gap-2 rounded-lg border border-slate-800 bg-slate-900/70 px-3.5 py-1.5 text-xs font-medium text-slate-400 transition hover:border-slate-700 hover:text-slate-200"
  >
    <span>{isOpen ? "▾" : "▸"}</span>
    <span>Sweep &amp; Normal Distribution Parameters</span>
    <span class="font-mono text-slate-500">
      (N={config.start_n}..{config.end_n}, step={config.step_n}, μ={config.mean}, σ={config.std_dev})
    </span>
  </button>

  {#if isOpen}
    <div
      class="mt-3 grid grid-cols-2 gap-3 rounded-xl border border-slate-800 bg-slate-900/90 p-4 text-left text-xs sm:grid-cols-3"
    >
      <label class="flex flex-col gap-1">
        <span class="text-slate-400">Start N</span>
        <input
          type="number"
          min="1"
          step="10"
          {disabled}
          value={config.start_n}
          oninput={(e) =>
            updateField("start_n", Math.max(1, Number(e.currentTarget.value) || 10))}
          class="rounded-lg border border-slate-700 bg-slate-950 px-2.5 py-1.5 font-mono text-slate-100 focus:border-sky-500 focus:outline-none"
        />
      </label>

      <label class="flex flex-col gap-1">
        <span class="text-slate-400">End N</span>
        <input
          type="number"
          min="10"
          step="100"
          {disabled}
          value={config.end_n}
          oninput={(e) =>
            updateField("end_n", Math.max(config.start_n, Number(e.currentTarget.value) || 5010))}
          class="rounded-lg border border-slate-700 bg-slate-950 px-2.5 py-1.5 font-mono text-slate-100 focus:border-sky-500 focus:outline-none"
        />
      </label>

      <label class="flex flex-col gap-1">
        <span class="text-slate-400">Step Increment</span>
        <input
          type="number"
          min="1"
          step="10"
          {disabled}
          value={config.step_n}
          oninput={(e) =>
            updateField("step_n", Math.max(1, Number(e.currentTarget.value) || 100))}
          class="rounded-lg border border-slate-700 bg-slate-950 px-2.5 py-1.5 font-mono text-slate-100 focus:border-sky-500 focus:outline-none"
        />
      </label>

      <label class="flex flex-col gap-1">
        <span class="text-slate-400">Normal Mean (μ)</span>
        <input
          type="number"
          step="10"
          {disabled}
          value={config.mean}
          oninput={(e) => updateField("mean", Number(e.currentTarget.value) || 0)}
          class="rounded-lg border border-slate-700 bg-slate-950 px-2.5 py-1.5 font-mono text-slate-100 focus:border-sky-500 focus:outline-none"
        />
      </label>

      <label class="flex flex-col gap-1">
        <span class="text-slate-400">Std Dev (σ &gt; 0)</span>
        <input
          type="number"
          min="0.1"
          step="50"
          {disabled}
          value={config.std_dev}
          oninput={(e) =>
            updateField("std_dev", Math.max(0.1, Number(e.currentTarget.value) || 1000))}
          class="rounded-lg border border-slate-700 bg-slate-950 px-2.5 py-1.5 font-mono text-slate-100 focus:border-sky-500 focus:outline-none"
        />
      </label>

      <label class="flex flex-col gap-1">
        <span class="text-slate-400">RNG Seed (optional)</span>
        <input
          type="text"
          placeholder="Random"
          {disabled}
          value={config.seed !== null ? String(config.seed) : ""}
          oninput={(e) => handleSeedChange(e.currentTarget.value)}
          class="rounded-lg border border-slate-700 bg-slate-950 px-2.5 py-1.5 font-mono text-slate-100 placeholder:text-slate-600 focus:border-sky-500 focus:outline-none"
        />
      </label>
    </div>
  {/if}
</div>
