<script lang="ts">
  import type {
    BenchmarkProgressPayload,
    BenchmarkStatus,
    ComplexityCurveId,
    ScaleMode,
  } from "$lib/types/benchmark";

  interface Props {
    points: BenchmarkProgressPayload[];
    status?: BenchmarkStatus;
    minN?: number;
    maxN?: number;
  }

  let { points, status = "idle", minN = 10, maxN = 5010 }: Props = $props();

  let scaleMode = $state<ScaleMode>("linear");
  let activeOverlays = $state<Record<ComplexityCurveId, boolean>>({
    "O(n)": false,
    "O(n log n)": false,
    "O(n^2)": false,
    "O(n^3)": false,
  });
  let hoveredIndex = $state<number | null>(null);

  // Automatically enable reference curve overlays when the simulation completes
  $effect(() => {
    if (status === "running" || status === "idle") {
      hoveredIndex = null;
      activeOverlays = {
        "O(n)": false,
        "O(n log n)": false,
        "O(n^2)": false,
        "O(n^3)": false,
      };
    } else if (status === "complete") {
      activeOverlays = {
        "O(n)": true,
        "O(n log n)": true,
        "O(n^2)": true,
        "O(n^3)": true,
      };
    }
  });

  const SVG_WIDTH = 920;
  const SVG_HEIGHT = 440;
  const PAD_LEFT = 76;
  const PAD_RIGHT = 92;
  const PAD_TOP = 28;
  const PAD_BOTTOM = 52;
  const PLOT_W = SVG_WIDTH - PAD_LEFT - PAD_RIGHT;
  const PLOT_H = SVG_HEIGHT - PAD_TOP - PAD_BOTTOM;

  const LOG_FLOOR_US = 0.05;

  const overlayMeta: { id: ComplexityCurveId; label: string; color: string }[] = [
    { id: "O(n)", label: "O(n)", color: "#34d399" },
    { id: "O(n log n)", label: "O(n log n)", color: "#38bdf8" },
    { id: "O(n^2)", label: "O(n²)", color: "#fbbf24" },
    { id: "O(n^3)", label: "O(n³)", color: "#c084fc" },
  ];

  function toggleOverlay(id: ComplexityCurveId) {
    activeOverlays[id] = !activeOverlays[id];
  }

  function formatDuration(us: number): string {
    if (us >= 1000) {
      return `${(us / 1000).toFixed(2)} ms`;
    }
    if (us >= 10) {
      return `${us.toFixed(1)} µs`;
    }
    return `${us.toFixed(2)} µs`;
  }

  let yBounds = $derived.by(() => {
    if (points.length === 0) {
      return { minUs: LOG_FLOOR_US, maxUs: 1000 };
    }
    let maxVal = 1;
    let minPositive = Number.POSITIVE_INFINITY;
    for (const p of points) {
      if (p.brute_force_duration_us > maxVal) maxVal = p.brute_force_duration_us;
      if (p.optimized_duration_us > maxVal) maxVal = p.optimized_duration_us;
      if (p.brute_force_duration_us > 0 && p.brute_force_duration_us < minPositive) {
        minPositive = p.brute_force_duration_us;
      }
      if (p.optimized_duration_us > 0 && p.optimized_duration_us < minPositive) {
        minPositive = p.optimized_duration_us;
      }
    }
    const safeMin = Number.isFinite(minPositive)
      ? Math.max(LOG_FLOOR_US, minPositive * 0.6)
      : LOG_FLOOR_US;
    return {
      minUs: safeMin,
      maxUs: Math.max(maxVal * 1.12, safeMin * 10),
    };
  });

  function mapX(n: number): number {
    const span = Math.max(1, maxN - minN);
    const ratio = (n - minN) / span;
    return PAD_LEFT + Math.min(1, Math.max(0, ratio)) * PLOT_W;
  }

  function mapY(durationUs: number): number {
    const { minUs, maxUs } = yBounds;
    if (scaleMode === "log") {
      const clamped = Math.max(minUs, durationUs);
      const logMin = Math.log10(minUs);
      const logMax = Math.log10(Math.max(maxUs, minUs * 10));
      const ratio = (Math.log10(clamped) - logMin) / Math.max(1e-6, logMax - logMin);
      return PAD_TOP + PLOT_H - Math.min(1, Math.max(0, ratio)) * PLOT_H;
    } else {
      const ratio = durationUs / Math.max(1e-6, maxUs);
      return PAD_TOP + PLOT_H - Math.min(1, Math.max(0, ratio)) * PLOT_H;
    }
  }

  let xTicks = $derived.by(() => {
    const ticks: number[] = [10, 1010, 2010, 3010, 4010, 5010];
    return ticks.map((value) => ({
      value,
      x: mapX(value),
    }));
  });

  let yTicks = $derived.by(() => {
    const { minUs, maxUs } = yBounds;
    const count = 5;
    const ticks: { value: number; y: number; label: string }[] = [];

    if (scaleMode === "log") {
      const logMin = Math.log10(minUs);
      const logMax = Math.log10(Math.max(maxUs, minUs * 10));
      for (let i = 0; i <= count; i++) {
        const val = Math.pow(10, logMin + ((logMax - logMin) * i) / count);
        ticks.push({
          value: val,
          y: mapY(val),
          label: formatDuration(val),
        });
      }
    } else {
      for (let i = 0; i <= count; i++) {
        const val = (maxUs * i) / count;
        ticks.push({
          value: val,
          y: mapY(val),
          label: formatDuration(val),
        });
      }
    }
    return ticks;
  });

  let bruteForcePath = $derived.by(() => {
    if (points.length === 0) return "";
    return points
      .map((p, idx) => `${idx === 0 ? "M" : "L"} ${mapX(p.n).toFixed(1)} ${mapY(p.brute_force_duration_us).toFixed(1)}`)
      .join(" ");
  });

  let optimizedPath = $derived.by(() => {
    if (points.length === 0) return "";
    return points
      .map((p, idx) => `${idx === 0 ? "M" : "L"} ${mapX(p.n).toFixed(1)} ${mapY(p.optimized_duration_us).toFixed(1)}`)
      .join(" ");
  });

  function rawComplexity(id: ComplexityCurveId, n: number): number {
    const safeN = Math.max(2, n);
    switch (id) {
      case "O(n)":
        return safeN;
      case "O(n log n)":
        return safeN * Math.log2(safeN);
      case "O(n^2)":
        return safeN * safeN;
      case "O(n^3)":
        return safeN * safeN * safeN;
    }
  }

  let referencePaths = $derived.by(() => {
    if (points.length < 2) return [];
    const anchor = points[points.length - 1];
    const anchorN = Math.max(2, anchor.n);

    // Choose distinct staggered label index positions along the curve so labels on the graph never collide
    const totalPts = points.length;
    const labelRankOffsets: Record<ComplexityCurveId, number> = {
      "O(n)": Math.max(1, Math.floor(totalPts * 0.62)),
      "O(n log n)": Math.max(1, Math.floor(totalPts * 0.78)),
      "O(n^2)": Math.max(1, Math.floor(totalPts * 0.68)),
      "O(n^3)": Math.max(1, Math.floor(totalPts * 0.84)),
    };

    const rawCurves = overlayMeta
      .filter((item) => activeOverlays[item.id])
      .map((item) => {
        const targetAnchorUs =
          item.id === "O(n)" || item.id === "O(n log n)"
            ? Math.max(LOG_FLOOR_US, anchor.optimized_duration_us)
            : Math.max(LOG_FLOOR_US, anchor.brute_force_duration_us);

        const baseAtAnchor = rawComplexity(item.id, anchorN);
        const scaleFactor = targetAnchorUs / Math.max(1e-9, baseAtAnchor);

        const d = points
          .map((p, idx) => {
            const yVal = rawComplexity(item.id, p.n) * scaleFactor;
            return `${idx === 0 ? "M" : "L"} ${mapX(p.n).toFixed(1)} ${mapY(yVal).toFixed(1)}`;
          })
          .join(" ");

        const endX = mapX(anchor.n);
        const endY = mapY(rawComplexity(item.id, anchorN) * scaleFactor);

        const inlineIdx = Math.min(totalPts - 1, labelRankOffsets[item.id]);
        const inlinePt = points[inlineIdx];
        const inlineX = mapX(inlinePt.n);
        const inlineY = mapY(rawComplexity(item.id, inlinePt.n) * scaleFactor);

        return {
          ...item,
          d,
          endX,
          endY,
          labelY: endY,
          inlineX,
          inlineY,
        };
      });

    // De-overlap right-hand margin labels if two curves share the same anchor point
    const sortedByY = [...rawCurves].sort((a, b) => a.endY - b.endY);
    const minGapPx = 18;
    for (let i = 1; i < sortedByY.length; i++) {
      if (sortedByY[i].labelY - sortedByY[i - 1].labelY < minGapPx) {
        sortedByY[i].labelY = Math.min(
          SVG_HEIGHT - PAD_BOTTOM + 6,
          sortedByY[i - 1].labelY + minGapPx
        );
      }
    }

    return rawCurves;
  });

  let hoveredPoint = $derived(
    hoveredIndex !== null && points[hoveredIndex] ? points[hoveredIndex] : null
  );

  function handleSvgMouseMove(event: MouseEvent & { currentTarget: SVGSVGElement }) {
    if (points.length === 0) {
      hoveredIndex = null;
      return;
    }
    const rect = event.currentTarget.getBoundingClientRect();
    const relX = ((event.clientX - rect.left) / rect.width) * SVG_WIDTH;

    let closestIdx = 0;
    let bestDist = Number.POSITIVE_INFINITY;
    for (let i = 0; i < points.length; i++) {
      const px = mapX(points[i].n);
      const dist = Math.abs(px - relX);
      if (dist < bestDist) {
        bestDist = dist;
        closestIdx = i;
      }
    }
    hoveredIndex = closestIdx;
  }

  function handleSvgMouseLeave() {
    hoveredIndex = null;
  }
</script>

<section
  class="rounded-2xl border border-slate-800 bg-slate-900/80 p-6 shadow-lg backdrop-blur"
  aria-label="Execution Time Line Chart"
>
  <div class="flex flex-wrap items-center justify-between gap-4 border-b border-slate-800 pb-4">
    <div>
      <h3 class="text-base font-semibold text-slate-100">
        Empirical Execution Time Curve (Brute Force vs. Optimized)
      </h3>
      <p class="text-xs text-slate-400">
        Input Size N (10..5010, step 100) vs. Measured Wall-Clock Duration in Rust
      </p>
    </div>

    <div class="flex flex-wrap items-center gap-3">
      <!-- Scale Toggle -->
      <div
        class="inline-flex rounded-lg border border-slate-800 bg-slate-950 p-1 text-xs"
        role="group"
        aria-label="Y-Axis Scale Mode"
      >
        <button
          type="button"
          class="rounded-md px-3 py-1 font-medium transition {scaleMode === 'linear'
            ? 'bg-sky-500/20 text-sky-300 border border-sky-500/40'
            : 'text-slate-400 hover:text-slate-200'}"
          onclick={() => (scaleMode = "linear")}
        >
          Linear
        </button>
        <button
          type="button"
          class="rounded-md px-3 py-1 font-medium transition {scaleMode === 'log'
            ? 'bg-sky-500/20 text-sky-300 border border-sky-500/40'
            : 'text-slate-400 hover:text-slate-200'}"
          onclick={() => (scaleMode = "log")}
        >
          Logarithmic
        </button>
      </div>

      <!-- Complexity Overlays -->
      <div class="flex flex-wrap items-center gap-1.5 text-xs">
        <span class="mr-1 text-slate-500">Reference Curves:</span>
        {#each overlayMeta as overlay (overlay.id)}
          <button
            type="button"
            class="inline-flex items-center gap-1.5 rounded-lg border px-2.5 py-1 font-mono transition {activeOverlays[
              overlay.id
            ]
              ? 'border-slate-600 bg-slate-800 text-slate-100'
              : 'border-slate-800 bg-slate-950/60 text-slate-400 hover:border-slate-700 hover:text-slate-300'}"
            onclick={() => toggleOverlay(overlay.id)}
          >
            <span
              class="h-2 w-2 rounded-full"
              style="background-color: {overlay.color}"
            ></span>
            {overlay.label}
          </button>
        {/each}
      </div>
    </div>
  </div>

  <!-- Legend -->
  <div class="mt-4 flex flex-wrap items-center justify-between gap-4 text-xs">
    <div class="flex flex-wrap items-center gap-5">
      <div class="flex items-center gap-2">
        <span class="h-3 w-3 rounded-full bg-rose-500"></span>
        <span class="font-medium text-slate-200">Brute Force</span>
      </div>
      <div class="flex items-center gap-2">
        <span class="h-3 w-3 rounded-full bg-sky-400"></span>
        <span class="font-medium text-slate-200">Optimized</span>
      </div>
      {#each referencePaths as ref (ref.id)}
        <div class="flex items-center gap-2">
          <span
            class="inline-block h-0.5 w-4 border-b-2 border-dashed"
            style="border-color: {ref.color}"
          ></span>
          <span class="font-mono text-slate-300">{ref.label} (normalized)</span>
        </div>
      {/each}
    </div>

    <span class="font-mono text-slate-400">
      {points.length} / 51 points plotted
    </span>
  </div>

  <!-- Interactive SVG Canvas -->
  <div class="relative mt-3 w-full overflow-hidden rounded-xl border border-slate-800/80 bg-slate-950/70 p-2">
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <svg
      viewBox="0 0 {SVG_WIDTH} {SVG_HEIGHT}"
      class="h-auto w-full select-none"
      onmousemove={handleSvgMouseMove}
      onmouseleave={handleSvgMouseLeave}
    >
      <!-- Horizontal Grid Lines & Y-Axis Labels -->
      {#each yTicks as tick, idx (idx)}
        <line
          x1={PAD_LEFT}
          y1={tick.y}
          x2={SVG_WIDTH - PAD_RIGHT}
          y2={tick.y}
          stroke="#1e293b"
          stroke-dasharray="4 4"
          stroke-width="1"
        />
        <text
          x={PAD_LEFT - 10}
          y={tick.y + 4}
          text-anchor="end"
          class="fill-slate-400 font-mono text-[11px]"
        >
          {tick.label}
        </text>
      {/each}

      <!-- Vertical Grid Lines & X-Axis Labels -->
      {#each xTicks as tick (tick.value)}
        <line
          x1={tick.x}
          y1={PAD_TOP}
          x2={tick.x}
          y2={SVG_HEIGHT - PAD_BOTTOM}
          stroke="#1e293b"
          stroke-dasharray="4 4"
          stroke-width="1"
        />
        <text
          x={tick.x}
          y={SVG_HEIGHT - PAD_BOTTOM + 20}
          text-anchor="middle"
          class="fill-slate-400 font-mono text-[11px]"
        >
          {tick.value}
        </text>
      {/each}

      <!-- Axis Titles -->
      <text
        x={PAD_LEFT + PLOT_W / 2}
        y={SVG_HEIGHT - 10}
        text-anchor="middle"
        class="fill-slate-400 text-xs font-medium"
      >
        Input Vector Length N (Vec&lt;i32&gt;)
      </text>

      <text
        x={18}
        y={PAD_TOP + PLOT_H / 2}
        text-anchor="middle"
        transform="rotate(-90 18 {PAD_TOP + PLOT_H / 2})"
        class="fill-slate-400 text-xs font-medium"
      >
        Execution Time ({scaleMode === "log" ? "Log Scale" : "Linear Scale"})
      </text>

      <!-- Axes Border Lines -->
      <line
        x1={PAD_LEFT}
        y1={PAD_TOP}
        x2={PAD_LEFT}
        y2={SVG_HEIGHT - PAD_BOTTOM}
        stroke="#334155"
        stroke-width="1.5"
      />
      <line
        x1={PAD_LEFT}
        y1={SVG_HEIGHT - PAD_BOTTOM}
        x2={SVG_WIDTH - PAD_RIGHT}
        y2={SVG_HEIGHT - PAD_BOTTOM}
        stroke="#334155"
        stroke-width="1.5"
      />

      <!-- Theoretical Complexity Reference Overlays & On-Graph Labels -->
      {#each referencePaths as ref (ref.id)}
        <path
          d={ref.d}
          fill="none"
          stroke={ref.color}
          stroke-width="1.85"
          stroke-dasharray="6 4"
          opacity="0.85"
        />

        <!-- Inline Pill Label on the Curve -->
        <g transform="translate({ref.inlineX}, {Math.max(PAD_TOP + 10, ref.inlineY - 12)})">
          <rect
            x="-34"
            y="-10"
            width="68"
            height="17"
            rx="5"
            fill="#020617"
            fill-opacity="0.9"
            stroke={ref.color}
            stroke-width="1"
          />
          <text
            x="0"
            y="2"
            text-anchor="middle"
            class="font-mono text-[10px] font-semibold"
            fill={ref.color}
          >
            {ref.label}
          </text>
        </g>

        <!-- Right-Edge End Label on the Graph -->
        <g>
          <circle cx={ref.endX} cy={ref.endY} r="3" fill={ref.color} />
          <text
            x={ref.endX + 8}
            y={ref.labelY + 3}
            text-anchor="start"
            class="font-mono text-[11px] font-bold"
            fill={ref.color}
          >
            {ref.label}
          </text>
        </g>
      {/each}

      <!-- Empirical Series Paths -->
      {#if bruteForcePath}
        <path
          d={bruteForcePath}
          fill="none"
          stroke="#f43f5e"
          stroke-width="2.5"
          stroke-linecap="round"
          stroke-linejoin="round"
        />
      {/if}

      {#if optimizedPath}
        <path
          d={optimizedPath}
          fill="none"
          stroke="#38bdf8"
          stroke-width="2.5"
          stroke-linecap="round"
          stroke-linejoin="round"
        />
      {/if}

      <!-- Data Points -->
      {#each points as pt, idx (pt.n)}
        <circle
          cx={mapX(pt.n)}
          cy={mapY(pt.brute_force_duration_us)}
          r={hoveredIndex === idx ? 5 : 3}
          fill="#f43f5e"
          stroke="#0f172a"
          stroke-width="1.5"
        />
        <circle
          cx={mapX(pt.n)}
          cy={mapY(pt.optimized_duration_us)}
          r={hoveredIndex === idx ? 5 : 3}
          fill="#38bdf8"
          stroke="#0f172a"
          stroke-width="1.5"
        />
      {/each}

      <!-- Hover Guide Line -->
      {#if hoveredPoint}
        <line
          x1={mapX(hoveredPoint.n)}
          y1={PAD_TOP}
          x2={mapX(hoveredPoint.n)}
          y2={SVG_HEIGHT - PAD_BOTTOM}
          stroke="#94a3b8"
          stroke-width="1"
          stroke-dasharray="3 3"
        />
      {/if}

      <!-- Empty State Overlay inside SVG -->
      {#if points.length === 0}
        <text
          x={PAD_LEFT + PLOT_W / 2}
          y={PAD_TOP + PLOT_H / 2}
          text-anchor="middle"
          class="fill-slate-500 text-sm"
        >
          Click "Begin Visualization" above to stream live benchmark measurements (N = 10..5010)
        </text>
      {/if}
    </svg>

    <!-- Floating Hover Tooltip -->
    {#if hoveredPoint}
      <div
        class="pointer-events-none absolute top-4 right-4 rounded-xl border border-slate-700/90 bg-slate-900/95 p-3.5 text-xs shadow-xl backdrop-blur"
      >
        <div class="mb-1.5 flex items-center justify-between gap-4 border-b border-slate-800 pb-1">
          <span class="font-mono font-bold text-slate-100">
            N = {hoveredPoint.n.toLocaleString()}
          </span>
          <span
            class="rounded px-1.5 py-0.5 font-mono text-[10px] font-semibold {hoveredPoint.outputs_match
              ? 'bg-emerald-500/20 text-emerald-300'
              : 'bg-rose-500/20 text-rose-300'}"
          >
            {hoveredPoint.outputs_match ? "OUTPUT MATCH" : "MISMATCH"}
          </span>
        </div>
        <div class="space-y-1 font-mono">
          <div class="flex items-center justify-between gap-4">
            <span class="text-rose-400">Brute Force:</span>
            <span class="font-semibold text-slate-100">
              {formatDuration(hoveredPoint.brute_force_duration_us)}
            </span>
          </div>
          <div class="flex items-center justify-between gap-4">
            <span class="text-sky-400">Optimized:</span>
            <span class="font-semibold text-slate-100">
              {formatDuration(hoveredPoint.optimized_duration_us)}
            </span>
          </div>
          <div class="flex items-center justify-between gap-4 border-t border-slate-800 pt-1">
            <span class="text-slate-400">Speedup Ratio:</span>
            <span class="font-semibold text-emerald-300">
              {hoveredPoint.speedup_ratio.toFixed(2)}×
            </span>
          </div>
        </div>
      </div>
    {/if}
  </div>
</section>
