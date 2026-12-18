<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import {
    DEFAULT_SAMPLE_DOCUMENT,
    MAX_INPUT_BYTES,
    formatBytes,
    formatUsShort,
    type ParsedDocumentResult,
    type TabId,
  } from "$lib/types";

  interface Props {
    docName: string;
    editorContent: string;
    iterations: number;
    sampleText: string;
    onUpdateDocName: (name: string) => void;
    onUpdateContent: (text: string) => void;
    onUpdateIterations: (n: number) => void;
    onParsedSingle: (result: ParsedDocumentResult) => void;
    onNavigate: (tab: TabId) => void;
  }

  let {
    docName,
    editorContent,
    iterations,
    sampleText,
    onUpdateDocName,
    onUpdateContent,
    onUpdateIterations,
    onParsedSingle,
    onNavigate,
  }: Props = $props();

  let isParsing = $state(false);
  let parseError = $state<string | null>(null);
  let lastParsedResult = $state<ParsedDocumentResult | null>(null);

  let saveFilePath = $state("");
  let saveMessage = $state<string | null>(null);
  let saveError = $state<string | null>(null);
  let isSaving = $state(false);

  let byteLength = $derived(new TextEncoder().encode(editorContent).length);
  let lineCount = $derived(editorContent.length === 0 ? 0 : editorContent.split("\n").length);

  function handleLoadSample() {
    onUpdateContent(sampleText || DEFAULT_SAMPLE_DOCUMENT);
    if (!docName.trim()) {
      onUpdateDocName("sample.sfae");
    }
    parseError = null;
  }

  async function handleParse() {
    parseError = null;
    saveMessage = null;
    saveError = null;

    if (!editorContent.trim()) {
      parseError = "Input is empty: first line must be head author '-[Head Author]-'.";
      return;
    }

    if (byteLength > MAX_INPUT_BYTES) {
      parseError = `Input size (${formatBytes(byteLength)}) exceeds the 10 MB maximum limit.`;
      return;
    }

    isParsing = true;
    try {
      const cleanIterations = Math.max(1, Math.floor(Number(iterations) || 30));
      const result = await invoke<ParsedDocumentResult>("parse_single_text", {
        name: docName.trim() || "manual.sfae",
        content: editorContent,
        iterations: cleanIterations,
      });
      lastParsedResult = result;
      onParsedSingle(result);
    } catch (err) {
      parseError = typeof err === "string" ? err : String(err);
    } finally {
      isParsing = false;
    }
  }

  async function handleSaveToDisk() {
    saveMessage = null;
    saveError = null;

    const targetPath = saveFilePath.trim();
    if (!targetPath) {
      saveError = "Enter a local file path (e.g., .agents/scratch/manual.sfae) to save to disk.";
      return;
    }

    isSaving = true;
    try {
      const savedPath = await invoke<string>("save_text_file", {
        path: targetPath,
        content: editorContent,
      });
      saveMessage = `Saved text to ${savedPath}`;
    } catch (err) {
      saveError = typeof err === "string" ? err : String(err);
    } finally {
      isSaving = false;
    }
  }

  function handleBrowserDownload() {
    const filename = docName.trim() || "manual.sfae";
    const blob = new Blob([editorContent], { type: "text/plain;charset=utf-8" });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = filename;
    document.body.appendChild(a);
    a.click();
    document.body.removeChild(a);
    URL.revokeObjectURL(url);
  }
</script>

<div class="space-y-4">
  <!-- Controls Header -->
  <section class="border border-neutral-200 bg-white p-4 rounded space-y-3">
    <div class="flex flex-wrap items-end justify-between gap-3">
      <div class="flex flex-wrap items-end gap-3">
        <div>
          <label for="single-doc-name" class="block text-xs font-medium text-neutral-700 mb-1">
            Document Name
          </label>
          <input
            id="single-doc-name"
            type="text"
            value={docName}
            oninput={(e) => onUpdateDocName(e.currentTarget.value)}
            placeholder="manual.sfae"
            class="px-2.5 py-1.5 text-sm border border-neutral-300 rounded bg-white text-neutral-900 w-52 focus:outline-none focus:border-neutral-600"
          />
        </div>

        <div>
          <label for="single-iterations" class="block text-xs font-medium text-neutral-700 mb-1">
            Benchmark Iterations (N)
          </label>
          <input
            id="single-iterations"
            type="number"
            min="1"
            max="10000"
            value={iterations}
            oninput={(e) => {
              const v = parseInt(e.currentTarget.value, 10);
              if (!Number.isNaN(v) && v >= 1) onUpdateIterations(v);
            }}
            class="px-2.5 py-1.5 text-sm border border-neutral-300 rounded bg-white text-neutral-900 w-28 focus:outline-none focus:border-neutral-600"
          />
        </div>

        <button
          type="button"
          onclick={handleLoadSample}
          class="px-3 py-1.5 text-sm font-medium border border-neutral-300 bg-white text-neutral-700 rounded hover:bg-neutral-50 cursor-pointer"
        >
          Load Sample
        </button>

        <button
          type="button"
          onclick={() => {
            onUpdateContent("");
            parseError = null;
          }}
          class="px-3 py-1.5 text-sm font-medium border border-neutral-300 bg-white text-neutral-700 rounded hover:bg-neutral-50 cursor-pointer"
        >
          Clear
        </button>
      </div>

      <button
        type="button"
        onclick={handleParse}
        disabled={isParsing}
        class="px-4 py-1.5 text-sm font-medium bg-neutral-900 text-white rounded hover:bg-neutral-800 disabled:opacity-50 cursor-pointer"
      >
        {isParsing ? "Parsing & Benchmarking..." : "Parse & Benchmark"}
      </button>
    </div>

    <!-- Save Raw Text Controls (FIO-02 / UI-01) -->
    <div class="pt-3 border-t border-neutral-200 flex flex-wrap items-center justify-between gap-2">
      <div class="flex flex-wrap items-center gap-2 flex-1 min-w-[280px]">
        <label for="save-raw-path" class="text-xs font-medium text-neutral-600 whitespace-nowrap">
          Save Raw Text to Path:
        </label>
        <input
          id="save-raw-path"
          type="text"
          bind:value={saveFilePath}
          placeholder=".agents/scratch/manual.sfae"
          class="px-2.5 py-1 text-xs border border-neutral-300 rounded bg-white text-neutral-900 flex-1 max-w-sm focus:outline-none focus:border-neutral-600 font-mono"
        />
        <button
          type="button"
          onclick={handleSaveToDisk}
          disabled={isSaving}
          class="px-2.5 py-1 text-xs font-medium border border-neutral-300 bg-neutral-50 text-neutral-800 rounded hover:bg-neutral-100 cursor-pointer"
        >
          {isSaving ? "Saving..." : "Save Text to Disk"}
        </button>
        <button
          type="button"
          onclick={handleBrowserDownload}
          class="px-2.5 py-1 text-xs font-medium border border-neutral-300 bg-white text-neutral-700 rounded hover:bg-neutral-50 cursor-pointer"
        >
          Download .sfae
        </button>
      </div>

      <div class="text-xs text-neutral-500 font-mono">
        {lineCount} lines · {formatBytes(byteLength)} / 10 MB
      </div>
    </div>

    {#if saveMessage}
      <div class="text-xs text-emerald-800 bg-emerald-50 border border-emerald-200 px-3 py-1.5 rounded">
        {saveMessage}
      </div>
    {/if}
    {#if saveError}
      <div class="text-xs text-red-800 bg-red-50 border border-red-200 px-3 py-1.5 rounded">
        {saveError}
      </div>
    {/if}
  </section>

  <!-- Syntax Error Banner -->
  {#if parseError}
    <div class="border border-red-300 bg-red-50 p-3.5 rounded text-sm text-red-900">
      <div class="font-semibold">Parse Error</div>
      <div class="mt-1 font-mono text-xs whitespace-pre-wrap">{parseError}</div>
    </div>
  {/if}

  <!-- Success Banner -->
  {#if lastParsedResult && !parseError}
    <div class="border border-neutral-300 bg-white p-3.5 rounded flex flex-wrap items-center justify-between gap-3 text-sm">
      <div>
        <div class="font-medium text-neutral-900">
          Parsed <span class="font-mono">{lastParsedResult.name}</span>
          ({lastParsedResult.ast.body.length} body elements, {lastParsedResult.benchmark.iterations} iterations)
        </div>
        <div class="text-xs text-neutral-600 mt-0.5">
          Unoptimized Mean: <span class="font-mono font-medium">{formatUsShort(lastParsedResult.benchmark.unoptimized_stats.mean_us)}</span>
          · Optimized Mean: <span class="font-mono font-medium">{formatUsShort(lastParsedResult.benchmark.optimized_stats.mean_us)}</span>
          · Speedup: <span class="font-mono font-semibold text-neutral-900">{lastParsedResult.benchmark.comparison.speedup_ratio.toFixed(2)}×</span>
        </div>
      </div>
      <div class="flex items-center gap-2">
        <button
          type="button"
          onclick={() => onNavigate("files")}
          class="px-3 py-1 text-xs font-medium border border-neutral-300 bg-white text-neutral-800 rounded hover:bg-neutral-50 cursor-pointer"
        >
          View in Files
        </button>
        <button
          type="button"
          onclick={() => onNavigate("results")}
          class="px-3 py-1 text-xs font-medium bg-neutral-900 text-white rounded hover:bg-neutral-800 cursor-pointer"
        >
          View Timing Results
        </button>
      </div>
    </div>
  {/if}

  <!-- Manual Text Editor -->
  <section class="border border-neutral-200 bg-white rounded overflow-hidden">
    <div class="px-4 py-2 border-b border-neutral-200 bg-neutral-50 flex items-center justify-between">
      <span class="text-xs font-medium text-neutral-700">SpaceFae Text Editor</span>
      <span class="text-xs text-neutral-500">First line must be <code class="font-mono">-[Head Author]-</code></span>
    </div>
    <textarea
      value={editorContent}
      oninput={(e) => onUpdateContent(e.currentTarget.value)}
      rows="20"
      spellcheck="false"
      placeholder="-[Some Head Author]-&#10;|Document Main Title|&#10;&#10;Type or paste SpaceFae text here..."
      class="w-full p-4 font-mono text-xs text-neutral-900 bg-white focus:outline-none resize-y leading-relaxed"
    ></textarea>
  </section>
</div>
