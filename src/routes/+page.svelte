<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { onMount } from "svelte";
  import DocumentationTab from "$lib/components/DocumentationTab.svelte";
  import FilesTab from "$lib/components/FilesTab.svelte";
  import ParseManyTab from "$lib/components/ParseManyTab.svelte";
  import ParseSingleTab from "$lib/components/ParseSingleTab.svelte";
  import ResultsTab from "$lib/components/ResultsTab.svelte";
  import {
    DEFAULT_SAMPLE_DOCUMENT,
    type BatchParseResult,
    type LatestBenchmarkRecord,
    type ParsedDocumentResult,
    type TabId,
  } from "$lib/types";

  // Default page is "documentation" as requested
  let activeTab = $state<TabId>("documentation");
  let iterations = $state<number>(30);

  let sampleText = $state<string>(DEFAULT_SAMPLE_DOCUMENT);
  let singleDocName = $state<string>("sample.sfae");
  let singleEditorContent = $state<string>(DEFAULT_SAMPLE_DOCUMENT);

  let parsedFiles = $state<ParsedDocumentResult[]>([]);
  let selectedFileIndex = $state<number>(0);
  let latestBenchmark = $state<LatestBenchmarkRecord | null>(null);

  onMount(async () => {
    try {
      const sample = await invoke<string>("get_sample_document");
      if (sample && sample.trim().length > 0) {
        sampleText = sample;
        singleEditorContent = sample;
      }
    } catch {
      // Fallback to DEFAULT_SAMPLE_DOCUMENT if running outside Tauri webview
    }
  });

  function formatTimestamp(): string {
    return new Date().toLocaleTimeString([], {
      hour: "2-digit",
      minute: "2-digit",
      second: "2-digit",
    });
  }

  function upsertParsedFiles(incoming: ParsedDocumentResult[]): number {
    const next = [...parsedFiles];
    let lastIndex = next.length - 1;

    for (const doc of incoming) {
      const existingIdx = next.findIndex((f) => f.name === doc.name);
      if (existingIdx >= 0) {
        next[existingIdx] = doc;
        lastIndex = existingIdx;
      } else {
        next.push(doc);
        lastIndex = next.length - 1;
      }
    }

    parsedFiles = next;
    return Math.max(0, lastIndex);
  }

  function handleParsedSingle(result: ParsedDocumentResult) {
    const idx = upsertParsedFiles([result]);
    selectedFileIndex = idx;
    latestBenchmark = {
      label: `Single Parse: ${result.name}`,
      timestamp: formatTimestamp(),
      isBatch: false,
      aggregateBenchmark: result.benchmark,
      files: [result],
    };
  }

  function handleParsedBatch(label: string, batch: BatchParseResult) {
    if (batch.files.length > 0) {
      const idx = upsertParsedFiles(batch.files);
      selectedFileIndex = idx;
      latestBenchmark = {
        label,
        timestamp: formatTimestamp(),
        isBatch: batch.files.length > 1,
        aggregateBenchmark: batch.aggregate_benchmark,
        files: batch.files,
      };
    }
  }

  function handleLoadSampleToSingle(text: string) {
    singleEditorContent = text;
    if (!singleDocName.trim()) {
      singleDocName = "sample.sfae";
    }
    activeTab = "parse-single";
  }

  function handleRemoveFile(idx: number) {
    const next = parsedFiles.filter((_, i) => i !== idx);
    parsedFiles = next;
    if (selectedFileIndex >= next.length) {
      selectedFileIndex = Math.max(0, next.length - 1);
    }
  }

  function handleClearAllFiles() {
    parsedFiles = [];
    selectedFileIndex = 0;
  }

  function handleOpenFileInViewer(fileName: string) {
    const idx = parsedFiles.findIndex((f) => f.name === fileName);
    if (idx >= 0) {
      selectedFileIndex = idx;
    }
    activeTab = "files";
  }

  const navTabs: Array<{ id: TabId; label: string }> = [
    { id: "documentation", label: "Documentation" },
    { id: "parse-single", label: "Parse Single" },
    { id: "parse-many", label: "Parse Many" },
    { id: "files", label: "Files" },
    { id: "results", label: "Results" },
  ];
</script>

<div class="min-h-screen bg-neutral-50 text-neutral-900 flex flex-col">
  <!-- Top Navigation Bar -->
  <header class="bg-white border-b border-neutral-200 sticky top-0 z-10">
    <div class="max-w-6xl mx-auto px-4 sm:px-6 flex flex-wrap items-center justify-between gap-3 h-14">
      <div class="flex items-center gap-6">
        <span class="text-sm font-bold tracking-tight text-neutral-900">
          SpaceFae Parser
        </span>

        <nav class="flex items-center gap-1" aria-label="Main Navigation">
          {#each navTabs as tab}
            {@const isActive = activeTab === tab.id}
            <button
              type="button"
              onclick={() => (activeTab = tab.id)}
              class="px-3 py-1.5 text-xs font-medium rounded transition-colors cursor-pointer flex items-center gap-1.5 {isActive
                ? 'bg-neutral-900 text-white'
                : 'text-neutral-700 hover:bg-neutral-100 hover:text-neutral-900'}"
            >
              <span>{tab.label}</span>
              {#if tab.id === "files" && parsedFiles.length > 0}
                <span
                  class="px-1.5 py-0.2 rounded text-[10px] font-mono {isActive
                    ? 'bg-neutral-700 text-white'
                    : 'bg-neutral-200 text-neutral-800'}"
                >
                  {parsedFiles.length}
                </span>
              {/if}
              {#if tab.id === "results" && latestBenchmark}
                <span
                  class="w-1.5 h-1.5 rounded-full {isActive
                    ? 'bg-emerald-400'
                    : 'bg-emerald-600'}"
                  title="Timing results available"
                ></span>
              {/if}
            </button>
          {/each}
        </nav>
      </div>

      <!-- Compact Iterations (N) Control in Top Bar -->
      <div class="flex items-center gap-2 text-xs">
        <label for="nav-iterations" class="text-neutral-600 font-medium">
          Runs (N):
        </label>
        <input
          id="nav-iterations"
          type="number"
          min="1"
          max="10000"
          value={iterations}
          oninput={(e) => {
            const v = parseInt(e.currentTarget.value, 10);
            if (!Number.isNaN(v) && v >= 1) iterations = v;
          }}
          class="w-16 px-2 py-1 text-xs font-mono border border-neutral-300 rounded bg-white text-neutral-900 focus:outline-none focus:border-neutral-600"
        />
      </div>
    </div>
  </header>

  <!-- Active Tab Content -->
  <main class="max-w-6xl w-full mx-auto px-4 sm:px-6 py-6 flex-1">
    {#if activeTab === "documentation"}
      <DocumentationTab
        {sampleText}
        onLoadSampleToSingle={handleLoadSampleToSingle}
      />
    {:else if activeTab === "parse-single"}
      <ParseSingleTab
        docName={singleDocName}
        editorContent={singleEditorContent}
        {iterations}
        {sampleText}
        onUpdateDocName={(name) => (singleDocName = name)}
        onUpdateContent={(text) => (singleEditorContent = text)}
        onUpdateIterations={(n) => (iterations = n)}
        onParsedSingle={handleParsedSingle}
        onNavigate={(tab) => (activeTab = tab)}
      />
    {:else if activeTab === "parse-many"}
      <ParseManyTab
        {iterations}
        {sampleText}
        onUpdateIterations={(n) => (iterations = n)}
        onParsedBatch={handleParsedBatch}
        onNavigate={(tab) => (activeTab = tab)}
      />
    {:else if activeTab === "files"}
      <FilesTab
        {parsedFiles}
        {selectedFileIndex}
        onSelectFile={(idx) => (selectedFileIndex = idx)}
        onRemoveFile={handleRemoveFile}
        onClearAllFiles={handleClearAllFiles}
        onNavigate={(tab) => (activeTab = tab)}
      />
    {:else if activeTab === "results"}
      <ResultsTab
        {latestBenchmark}
        onOpenFileInViewer={handleOpenFileInViewer}
        onNavigate={(tab) => (activeTab = tab)}
      />
    {/if}
  </main>
</div>
