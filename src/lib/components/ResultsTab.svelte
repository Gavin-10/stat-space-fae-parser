<script lang="ts">
  import {
    formatBytes,
    formatUs,
    formatUsShort,
    type BenchmarkComparison,
    type LatestBenchmarkRecord,
    type TabId,
  } from "$lib/types";

  interface Props {
    latestBenchmark: LatestBenchmarkRecord | null;
    onOpenFileInViewer: (fileName: string) => void;
    onNavigate: (tab: TabId) => void;
  }

  let { latestBenchmark, onOpenFileInViewer, onNavigate }: Props = $props();

  // "aggregate" or index string "0", "1", ... into latestBenchmark.files
  let selectedTarget = $state<string>("aggregate");

  // Reset selectedTarget to "aggregate" whenever latestBenchmark changes
  let activeSelection = $derived.by(() => {
    if (!latestBenchmark) return null;
    if (
      selectedTarget !== "aggregate" &&
      latestBenchmark.files.length > 0
    ) {
      const idx = parseInt(selectedTarget, 10);
      if (!Number.isNaN(idx) && latestBenchmark.files[idx]) {
        const f = latestBenchmark.files[idx];
        return {
          title: `File: ${f.name} (${formatBytes(f.size_bytes)})`,
          benchmark: f.benchmark,
          singleUnoptUs: f.unoptimized_single_us,
          singleOptUs: f.optimized_single_us,
        };
      }
    }
    const agg = latestBenchmark.aggregateBenchmark;
    return {
      title:
        latestBenchmark.files.length > 1
          ? `Batch Aggregate (${latestBenchmark.files.length} files)`
          : latestBenchmark.files[0]
            ? `File: ${latestBenchmark.files[0].name} (${formatBytes(latestBenchmark.files[0].size_bytes)})`
            : latestBenchmark.label,
      benchmark: agg,
      singleUnoptUs: agg.unoptimized_timings_us[0] ?? 0,
      singleOptUs: agg.optimized_timings_us[0] ?? 0,
    };
  });

  interface HistogramBin {
    lowUs: number;
    highUs: number;
    label: string;
    unoptCount: number;
    optCount: number;
  }

  function buildHistogramBins(bmk: BenchmarkComparison): {
    bins: HistogramBin[];
    maxBinCount: number;
  } {
    const all = [...bmk.unoptimized_timings_us, ...bmk.optimized_timings_us].filter(
      (v) => Number.isFinite(v)
    );
    if (all.length === 0) {
      return { bins: [], maxBinCount: 1 };
    }

    let minVal = Math.min(...all);
    let maxVal = Math.max(...all);
    if (maxVal <= minVal) {
      maxVal = minVal + 1.0;
    }

    const binCount = Math.min(12, Math.max(5, Math.ceil(Math.sqrt(all.length))));
    const step = (maxVal - minVal) / binCount;

    const bins: HistogramBin[] = Array.from({ length: binCount }, (_, i) => {
      const lowUs = minVal + i * step;
      const highUs = i === binCount - 1 ? maxVal : minVal + (i + 1) * step;
      return {
        lowUs,
        highUs,
        label: `${lowUs.toFixed(1)}–${highUs.toFixed(1)}`,
        unoptCount: 0,
        optCount: 0,
      };
    });

    for (const v of bmk.unoptimized_timings_us) {
      if (!Number.isFinite(v)) continue;
      const idx = Math.min(
        binCount - 1,
        Math.max(0, Math.floor((v - minVal) / step))
      );
      bins[idx].unoptCount += 1;
    }

    for (const v of bmk.optimized_timings_us) {
      if (!Number.isFinite(v)) continue;
      const idx = Math.min(
        binCount - 1,
        Math.max(0, Math.floor((v - minVal) / step))
      );
      bins[idx].optCount += 1;
    }

    let maxBinCount = 1;
    for (const b of bins) {
      if (b.unoptCount > maxBinCount) maxBinCount = b.unoptCount;
      if (b.optCount > maxBinCount) maxBinCount = b.optCount;
    }

    return { bins, maxBinCount };
  }

  let histogramData = $derived(
    activeSelection ? buildHistogramBins(activeSelection.benchmark) : { bins: [], maxBinCount: 1 }
  );

  let maxIterationUs = $derived.by(() => {
    if (!activeSelection) return 1;
    const bmk = activeSelection.benchmark;
    const all = [...bmk.unoptimized_timings_us, ...bmk.optimized_timings_us];
    const m = Math.max(1, ...all);
    return m;
  });
</script>

{#if !latestBenchmark || !activeSelection}
  <section class="border border-neutral-200 bg-white p-8 rounded text-center space-y-3">
    <h2 class="text-base font-semibold text-neutral-900">No Timing Results Yet</h2>
    <p class="text-sm text-neutral-600 max-w-md mx-auto">
      Run a parse in <strong>Parse Single</strong> or upload files in
      <strong>Parse Many</strong> to view side-by-side statistical comparisons and timing distributions here.
    </p>
    <div class="flex items-center justify-center gap-2 pt-1">
      <button
        type="button"
        onclick={() => onNavigate("parse-single")}
        class="px-3 py-1.5 text-xs font-medium bg-neutral-900 text-white rounded hover:bg-neutral-800 cursor-pointer"
      >
        Go to Parse Single
      </button>
      <button
        type="button"
        onclick={() => onNavigate("parse-many")}
        class="px-3 py-1.5 text-xs font-medium border border-neutral-300 bg-white text-neutral-800 rounded hover:bg-neutral-50 cursor-pointer"
      >
        Go to Parse Many
      </button>
    </div>
  </section>
{:else}
  {@const bmk = activeSelection.benchmark}
  {@const unopt = bmk.unoptimized_stats}
  {@const opt = bmk.optimized_stats}
  {@const comp = bmk.comparison}

  <div class="space-y-5">
    <!-- Top Banner & Scope Selector -->
    <section class="border border-neutral-200 bg-white p-4 rounded flex flex-wrap items-center justify-between gap-3">
      <div>
        <div class="flex items-center gap-2">
          <h1 class="text-base font-semibold text-neutral-900">
            Most Recent Timing Results
          </h1>
          <span class="text-xs px-2 py-0.5 bg-neutral-100 border border-neutral-200 rounded text-neutral-700">
            {latestBenchmark.label}
          </span>
        </div>
        <p class="text-xs text-neutral-500 mt-0.5">
          Recorded at {latestBenchmark.timestamp} · Inspecting: <span class="font-medium text-neutral-800">{activeSelection.title}</span>
        </p>
      </div>

      {#if latestBenchmark.files.length > 1}
        <div class="flex items-center gap-2">
          <label for="results-scope-select" class="text-xs font-medium text-neutral-700">
            Inspect Dataset:
          </label>
          <select
            id="results-scope-select"
            bind:value={selectedTarget}
            class="px-2.5 py-1.5 text-xs border border-neutral-300 rounded bg-white text-neutral-900 focus:outline-none focus:border-neutral-600"
          >
            <option value="aggregate">
              Batch Aggregate ({latestBenchmark.files.length} files combined)
            </option>
            {#each latestBenchmark.files as f, idx}
              <option value={String(idx)}>
                {f.name} ({formatBytes(f.size_bytes)})
              </option>
            {/each}
          </select>
        </div>
      {/if}
    </section>

    <!-- Key Summary Metrics Row -->
    <section class="grid grid-cols-1 sm:grid-cols-3 gap-3">
      <div class="border border-neutral-200 bg-white p-3.5 rounded">
        <div class="text-xs text-neutral-500">Unoptimized Mean (N={bmk.iterations})</div>
        <div class="text-lg font-semibold font-mono text-neutral-900 mt-0.5">
          {formatUsShort(unopt.mean_us)}
        </div>
        <div class="text-[11px] text-neutral-500 font-mono">
          s = {unopt.std_dev_us.toFixed(2)} µs
        </div>
      </div>

      <div class="border border-neutral-200 bg-white p-3.5 rounded">
        <div class="text-xs text-neutral-500">Optimized Mean (N={bmk.iterations})</div>
        <div class="text-lg font-semibold font-mono text-neutral-900 mt-0.5">
          {formatUsShort(opt.mean_us)}
        </div>
        <div class="text-[11px] text-neutral-500 font-mono">
          s = {opt.std_dev_us.toFixed(2)} µs
        </div>
      </div>

      <div class="border border-neutral-200 bg-white p-3.5 rounded">
        <div class="text-xs text-neutral-500">Speedup Factor</div>
        <div class="text-lg font-semibold font-mono text-neutral-900 mt-0.5">
          {comp.speedup_ratio.toFixed(2)}×
        </div>
        <div class="text-[11px] text-neutral-600">
          {comp.percent_reduction.toFixed(1)}% time reduction
        </div>
      </div>
    </section>

    <!-- Side-by-Side Statistical Comparison Table (UI-04) -->
    <section class="border border-neutral-200 bg-white rounded overflow-hidden">
      <div class="px-4 py-2.5 bg-neutral-50 border-b border-neutral-200 flex items-center justify-between">
        <h2 class="text-sm font-semibold text-neutral-900">
          Side-by-Side Statistical Comparison Table
        </h2>
        <span class="text-xs text-neutral-500 font-mono">
          Measured via Rust std::time::Instant
        </span>
      </div>

      <div class="overflow-x-auto">
        <table class="w-full text-left border-collapse text-xs">
          <thead>
            <tr class="border-b border-neutral-200 bg-neutral-50 text-neutral-700">
              <th class="py-2.5 px-4 font-semibold">Metric</th>
              <th class="py-2.5 px-4 font-semibold">Unoptimized Parser</th>
              <th class="py-2.5 px-4 font-semibold">Optimized Parser</th>
              <th class="py-2.5 px-4 font-semibold">Comparison / Notes</th>
            </tr>
          </thead>
          <tbody class="divide-y divide-neutral-200 font-mono text-neutral-800">
            <tr>
              <td class="py-2 px-4 font-sans font-medium text-neutral-900">
                Single-Run Duration (Run #1)
              </td>
              <td class="py-2 px-4">{formatUs(activeSelection.singleUnoptUs)}</td>
              <td class="py-2 px-4">{formatUs(activeSelection.singleOptUs)}</td>
              <td class="py-2 px-4 font-sans text-neutral-600">
                Initial cold/first iteration duration
              </td>
            </tr>

            <tr>
              <td class="py-2 px-4 font-sans font-medium text-neutral-900">
                Sample Size (N)
              </td>
              <td class="py-2 px-4">{unopt.count} runs</td>
              <td class="py-2 px-4">{opt.count} runs</td>
              <td class="py-2 px-4 font-sans text-neutral-600">
                Identical AST verified on all {bmk.iterations} runs
              </td>
            </tr>

            <tr class="bg-neutral-50/60">
              <td class="py-2 px-4 font-sans font-semibold text-neutral-900">
                Mean Execution Time (x̄)
              </td>
              <td class="py-2 px-4 font-semibold">{formatUs(unopt.mean_us)}</td>
              <td class="py-2 px-4 font-semibold">{formatUs(opt.mean_us)}</td>
              <td class="py-2 px-4 font-sans text-neutral-700">
                Δx̄ = <span class="font-mono font-semibold">{formatUs(comp.mean_diff_us)}</span> ({comp.percent_reduction.toFixed(2)}% reduction)
              </td>
            </tr>

            <tr>
              <td class="py-2 px-4 font-sans font-medium text-neutral-900">
                Median Execution Time
              </td>
              <td class="py-2 px-4">{formatUs(unopt.median_us)}</td>
              <td class="py-2 px-4">{formatUs(opt.median_us)}</td>
              <td class="py-2 px-4 font-sans text-neutral-600">
                50th percentile run duration
              </td>
            </tr>

            <tr>
              <td class="py-2 px-4 font-sans font-medium text-neutral-900">
                Sample Standard Deviation (s)
              </td>
              <td class="py-2 px-4">{formatUs(unopt.std_dev_us)}</td>
              <td class="py-2 px-4">{formatUs(opt.std_dev_us)}</td>
              <td class="py-2 px-4 font-sans text-neutral-600">
                Bessel-corrected sample std dev (N − 1)
              </td>
            </tr>

            <tr>
              <td class="py-2 px-4 font-sans font-medium text-neutral-900">
                Minimum / Maximum
              </td>
              <td class="py-2 px-4">
                {unopt.min_us.toFixed(2)} µs / {unopt.max_us.toFixed(2)} µs
              </td>
              <td class="py-2 px-4">
                {opt.min_us.toFixed(2)} µs / {opt.max_us.toFixed(2)} µs
              </td>
              <td class="py-2 px-4 font-sans text-neutral-600">
                Observed range across N runs
              </td>
            </tr>

            <tr>
              <td class="py-2 px-4 font-sans font-medium text-neutral-900">
                Total Time Across N Runs
              </td>
              <td class="py-2 px-4">{formatUs(unopt.total_us)}</td>
              <td class="py-2 px-4">{formatUs(opt.total_us)}</td>
              <td class="py-2 px-4 font-sans text-neutral-600">
                Cumulative benchmark time
              </td>
            </tr>

            <tr class="bg-neutral-50/60">
              <td class="py-2 px-4 font-sans font-semibold text-neutral-900">
                Speedup Factor (x̄_unopt / x̄_opt)
              </td>
              <td class="py-2 px-4">1.00× (Baseline)</td>
              <td class="py-2 px-4 font-semibold">{comp.speedup_ratio.toFixed(3)}×</td>
              <td class="py-2 px-4 font-sans text-neutral-700">
                Optimized parser is {comp.speedup_ratio.toFixed(2)}× faster on average
              </td>
            </tr>
          </tbody>
        </table>
      </div>
    </section>

    <!-- Visual Charts Section (UI-05): Histogram & Per-Iteration Run-Time Distribution -->
    <div class="grid grid-cols-1 lg:grid-cols-2 gap-4">
      <!-- Chart 1: Execution Time Frequency Histogram -->
      <section class="border border-neutral-200 bg-white p-4 rounded space-y-3">
        <div class="flex flex-wrap items-center justify-between gap-2">
          <div>
            <h3 class="text-sm font-semibold text-neutral-900">
              Execution Time Histogram (µs)
            </h3>
            <p class="text-xs text-neutral-500">
              Frequency distribution of run times across {bmk.iterations} iterations
            </p>
          </div>
          <div class="flex items-center gap-3 text-xs">
            <span class="flex items-center gap-1.5">
              <span class="inline-block w-3 h-3 bg-neutral-400 rounded-xs"></span>
              Unoptimized
            </span>
            <span class="flex items-center gap-1.5">
              <span class="inline-block w-3 h-3 bg-neutral-900 rounded-xs"></span>
              Optimized
            </span>
          </div>
        </div>

        {#if histogramData.bins.length > 0}
          {@const svgWidth = 520}
          {@const svgHeight = 230}
          {@const padLeft = 36}
          {@const padRight = 14}
          {@const padTop = 16}
          {@const padBottom = 52}
          {@const plotW = svgWidth - padLeft - padRight}
          {@const plotH = svgHeight - padTop - padBottom}
          {@const binW = plotW / histogramData.bins.length}

          <svg
            viewBox={`0 0 ${svgWidth} ${svgHeight}`}
            class="w-full h-auto border border-neutral-100 bg-neutral-50/50 rounded"
            role="img"
            aria-label="Execution time histogram comparing unoptimized and optimized parsers"
          >
            <!-- Horizontal grid lines -->
            {#each [0, 0.25, 0.5, 0.75, 1] as frac}
              {@const y = padTop + plotH * (1 - frac)}
              {@const countVal = Math.round(histogramData.maxBinCount * frac)}
              <line
                x1={padLeft}
                y1={y}
                x2={svgWidth - padRight}
                y2={y}
                stroke="#e5e5e5"
                stroke-width="1"
              />
              <text
                x={padLeft - 6}
                y={y + 3}
                text-anchor="end"
                font-size="9"
                fill="#737373"
                font-family="monospace"
              >
                {countVal}
              </text>
            {/each}

            <!-- Bars per bin -->
            {#each histogramData.bins as bin, i}
              {@const groupX = padLeft + i * binW}
              {@const barW = Math.max(4, (binW - 6) / 2)}
              {@const unoptH = (bin.unoptCount / histogramData.maxBinCount) * plotH}
              {@const optH = (bin.optCount / histogramData.maxBinCount) * plotH}

              <!-- Unoptimized bar -->
              <rect
                x={groupX + 2}
                y={padTop + plotH - unoptH}
                width={barW}
                height={Math.max(0, unoptH)}
                fill="#a3a3a3"
              >
                <title>Unoptimized ({bin.label} µs): {bin.unoptCount} runs</title>
              </rect>

              <!-- Optimized bar -->
              <rect
                x={groupX + 2 + barW + 1}
                y={padTop + plotH - optH}
                width={barW}
                height={Math.max(0, optH)}
                fill="#171717"
              >
                <title>Optimized ({bin.label} µs): {bin.optCount} runs</title>
              </rect>

              <!-- Bin label -->
              <text
                x={groupX + binW / 2}
                y={padTop + plotH + 14}
                text-anchor="end"
                transform={`rotate(-28, ${groupX + binW / 2}, ${padTop + plotH + 14})`}
                font-size="8.5"
                fill="#525252"
                font-family="monospace"
              >
                {bin.lowUs.toFixed(0)}µs
              </text>
            {/each}

            <!-- Axes -->
            <line
              x1={padLeft}
              y1={padTop}
              x2={padLeft}
              y2={padTop + plotH}
              stroke="#a3a3a3"
              stroke-width="1"
            />
            <line
              x1={padLeft}
              y1={padTop + plotH}
              x2={svgWidth - padRight}
              y2={padTop + plotH}
              stroke="#a3a3a3"
              stroke-width="1"
            />
          </svg>
        {/if}
      </section>

      <!-- Chart 2: Per-Iteration Run-Time Distribution -->
      <section class="border border-neutral-200 bg-white p-4 rounded space-y-3">
        <div class="flex flex-wrap items-center justify-between gap-2">
          <div>
            <h3 class="text-sm font-semibold text-neutral-900">
              Per-Iteration Execution Time (µs)
            </h3>
            <p class="text-xs text-neutral-500">
              Run duration across iterations 1 to {bmk.iterations}
            </p>
          </div>
          <div class="flex items-center gap-3 text-xs">
            <span class="flex items-center gap-1.5">
              <span class="inline-block w-3 h-3 bg-neutral-400 rounded-xs"></span>
              Unoptimized
            </span>
            <span class="flex items-center gap-1.5">
              <span class="inline-block w-3 h-3 bg-neutral-900 rounded-xs"></span>
              Optimized
            </span>
          </div>
        </div>

        {#if bmk.unoptimized_timings_us.length > 0}
          {@const svgWidth = 520}
          {@const svgHeight = 230}
          {@const padLeft = 46}
          {@const padRight = 14}
          {@const padTop = 16}
          {@const padBottom = 36}
          {@const plotW = svgWidth - padLeft - padRight}
          {@const plotH = svgHeight - padTop - padBottom}
          {@const count = Math.min(60, bmk.unoptimized_timings_us.length)}
          {@const slotW = plotW / Math.max(1, count)}

          <svg
            viewBox={`0 0 ${svgWidth} ${svgHeight}`}
            class="w-full h-auto border border-neutral-100 bg-neutral-50/50 rounded"
            role="img"
            aria-label="Per-iteration execution time chart"
          >
            {#each [0, 0.25, 0.5, 0.75, 1] as frac}
              {@const y = padTop + plotH * (1 - frac)}
              {@const valUs = maxIterationUs * frac}
              <line
                x1={padLeft}
                y1={y}
                x2={svgWidth - padRight}
                y2={y}
                stroke="#e5e5e5"
                stroke-width="1"
              />
              <text
                x={padLeft - 6}
                y={y + 3}
                text-anchor="end"
                font-size="8.5"
                fill="#737373"
                font-family="monospace"
              >
                {valUs.toFixed(0)}
              </text>
            {/each}

            {#each bmk.unoptimized_timings_us.slice(0, count) as unoptVal, idx}
              {@const optVal = bmk.optimized_timings_us[idx] ?? 0}
              {@const x0 = padLeft + idx * slotW}
              {@const barW = Math.max(1.5, (slotW - 2) / 2)}
              {@const unoptH = (unoptVal / maxIterationUs) * plotH}
              {@const optH = (optVal / maxIterationUs) * plotH}

              <rect
                x={x0 + 0.5}
                y={padTop + plotH - unoptH}
                width={barW}
                height={Math.max(1, unoptH)}
                fill="#a3a3a3"
              >
                <title>Run #{idx + 1} Unoptimized: {unoptVal.toFixed(2)} µs</title>
              </rect>
              <rect
                x={x0 + 0.5 + barW}
                y={padTop + plotH - optH}
                width={barW}
                height={Math.max(1, optH)}
                fill="#171717"
              >
                <title>Run #{idx + 1} Optimized: {optVal.toFixed(2)} µs</title>
              </rect>
            {/each}

            <line
              x1={padLeft}
              y1={padTop}
              x2={padLeft}
              y2={padTop + plotH}
              stroke="#a3a3a3"
              stroke-width="1"
            />
            <line
              x1={padLeft}
              y1={padTop + plotH}
              x2={svgWidth - padRight}
              y2={padTop + plotH}
              stroke="#a3a3a3"
              stroke-width="1"
            />

            <text
              x={padLeft + plotW / 2}
              y={svgHeight - 8}
              text-anchor="middle"
              font-size="9"
              fill="#525252"
            >
              Iteration Index (1 to {count}{bmk.unoptimized_timings_us.length > count ? ` of ${bmk.unoptimized_timings_us.length}` : ""})
            </text>
          </svg>
        {/if}
      </section>
    </div>

    <!-- Per-File Breakdown Table for Multi-File Batch Uploads -->
    {#if latestBenchmark.files.length > 1}
      <section class="border border-neutral-200 bg-white rounded overflow-hidden">
        <div class="px-4 py-2.5 bg-neutral-50 border-b border-neutral-200 flex items-center justify-between">
          <h2 class="text-sm font-semibold text-neutral-900">
            Per-File Batch Timing Summary ({latestBenchmark.files.length} files)
          </h2>
          <span class="text-xs text-neutral-500">
            Click a row action to inspect individual stats or view parsed AST
          </span>
        </div>

        <div class="overflow-x-auto">
          <table class="w-full text-left border-collapse text-xs">
            <thead>
              <tr class="border-b border-neutral-200 bg-neutral-50 text-neutral-700">
                <th class="py-2 px-4 font-semibold">File</th>
                <th class="py-2 px-4 font-semibold">Size</th>
                <th class="py-2 px-4 font-semibold">Unopt Mean</th>
                <th class="py-2 px-4 font-semibold">Opt Mean</th>
                <th class="py-2 px-4 font-semibold">Speedup</th>
                <th class="py-2 px-4 font-semibold text-right">Actions</th>
              </tr>
            </thead>
            <tbody class="divide-y divide-neutral-200 font-mono text-neutral-800">
              {#each latestBenchmark.files as f, idx}
                <tr class="hover:bg-neutral-50">
                  <td class="py-2 px-4 font-semibold text-neutral-900">{f.name}</td>
                  <td class="py-2 px-4 text-neutral-600">{formatBytes(f.size_bytes)}</td>
                  <td class="py-2 px-4">{formatUsShort(f.benchmark.unoptimized_stats.mean_us)}</td>
                  <td class="py-2 px-4">{formatUsShort(f.benchmark.optimized_stats.mean_us)}</td>
                  <td class="py-2 px-4 font-semibold">
                    {f.benchmark.comparison.speedup_ratio.toFixed(2)}×
                  </td>
                  <td class="py-2 px-4 text-right font-sans space-x-2">
                    <button
                      type="button"
                      onclick={() => (selectedTarget = String(idx))}
                      class="text-xs text-neutral-700 underline hover:text-neutral-900 cursor-pointer"
                    >
                      Inspect Stats
                    </button>
                    <button
                      type="button"
                      onclick={() => onOpenFileInViewer(f.name)}
                      class="text-xs text-neutral-700 underline hover:text-neutral-900 cursor-pointer"
                    >
                      View AST
                    </button>
                  </td>
                </tr>
              {/each}
            </tbody>
          </table>
        </div>
      </section>
    {/if}
  </div>
{/if}
