<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import {
    DEFAULT_SAMPLE_DOCUMENT,
    MAX_INPUT_BYTES,
    formatBytes,
    formatUsShort,
    type BatchParseResult,
    type FileInputPayload,
    type TabId,
  } from "$lib/types";

  interface QueuedTextFile {
    id: string;
    name: string;
    sizeBytes: number;
    file?: File;
    inlineContent?: string;
  }

  interface Props {
    iterations: number;
    sampleText: string;
    onUpdateIterations: (n: number) => void;
    onParsedBatch: (label: string, batch: BatchParseResult) => void;
    onNavigate: (tab: TabId) => void;
  }

  let {
    iterations,
    sampleText,
    onUpdateIterations,
    onParsedBatch,
    onNavigate,
  }: Props = $props();

  let queuedFiles = $state<QueuedTextFile[]>([]);
  let isDragging = $state(false);
  let isParsingQueue = $state(false);
  let queueError = $state<string | null>(null);

  let localPath = $state("");
  let isParsingPath = $state(false);
  let pathError = $state<string | null>(null);

  let lastBatchResult = $state<BatchParseResult | null>(null);
  let lastBatchLabel = $state("");

  let fileInputEl = $state<HTMLInputElement | null>(null);
  let folderInputEl = $state<HTMLInputElement | null>(null);

  function isCandidateFilename(name: string): boolean {
    const base = name.split("/").pop() || name;
    if (base.startsWith(".")) return false;
    const dotIdx = base.lastIndexOf(".");
    if (dotIdx === -1) return true;
    const ext = base.slice(dotIdx + 1).toLowerCase();
    return ["txt", "sfae", "fae", "sf", "md"].includes(ext);
  }

  function addBrowserFiles(fileList: FileList | File[]) {
    queueError = null;
    const incoming = Array.from(fileList);
    const updated = [...queuedFiles];

    for (const f of incoming) {
      const displayName = f.webkitRelativePath || f.name;
      if (!isCandidateFilename(displayName)) continue;
      const id = `${displayName}-${f.size}-${f.lastModified}`;
      if (!updated.some((q) => q.id === id)) {
        updated.push({
          id,
          name: displayName,
          sizeBytes: f.size,
          file: f,
        });
      }
    }

    queuedFiles = updated;
  }

  function handleFileInputChange(e: Event) {
    const target = e.currentTarget as HTMLInputElement;
    if (target.files && target.files.length > 0) {
      addBrowserFiles(target.files);
    }
    target.value = "";
  }

  function handleDrop(e: DragEvent) {
    e.preventDefault();
    isDragging = false;
    if (e.dataTransfer?.files && e.dataTransfer.files.length > 0) {
      addBrowserFiles(e.dataTransfer.files);
    }
  }

  function removeQueuedFile(id: string) {
    queuedFiles = queuedFiles.filter((q) => q.id !== id);
  }

  function clearQueue() {
    queuedFiles = [];
    queueError = null;
  }

  function addSampleFilesToQueue() {
    queueError = null;
    const baseDoc = sampleText || DEFAULT_SAMPLE_DOCUMENT;
    const samples: Array<{ name: string; content: string }> = [
      { name: "sample_alpha.sfae", content: baseDoc },
      {
        name: "sample_beta.sfae",
        content: `${baseDoc}\n\n||Additional Section|| \`extra_ref\`\n\nAnother paragraph block for batch testing.\n\n-> Reference to extra section: \`extra_ref\``,
      },
      {
        name: "sample_gamma.sfae",
        content: Array.from({ length: 5 }, (_, idx) =>
          idx === 0
            ? baseDoc
            : `||Batch Section ${idx}|| \`batch_sec_${idx}\`\n\nRepeated paragraph content for document scaling test ${idx}.\n\n-> Pointing to batch section: \`batch_sec_${idx}\``
        ).join("\n\n"),
      },
    ];

    const updated = [...queuedFiles];
    for (const s of samples) {
      const bytes = new TextEncoder().encode(s.content).length;
      const id = `sample-${s.name}-${bytes}`;
      if (!updated.some((q) => q.id === id)) {
        updated.push({
          id,
          name: s.name,
          sizeBytes: bytes,
          inlineContent: s.content,
        });
      }
    }
    queuedFiles = updated;
  }

  async function handleParseUploadedFiles() {
    queueError = null;
    pathError = null;

    if (queuedFiles.length === 0) {
      queueError = "Queue at least one text file before parsing.";
      return;
    }

    isParsingQueue = true;
    try {
      const payloads: FileInputPayload[] = [];
      for (const item of queuedFiles) {
        if (item.sizeBytes > MAX_INPUT_BYTES) {
          queueError = `File '${item.name}' (${formatBytes(item.sizeBytes)}) exceeds the 10 MB limit.`;
          isParsingQueue = false;
          return;
        }
        const content =
          item.inlineContent !== undefined
            ? item.inlineContent
            : item.file
              ? await item.file.text()
              : "";
        payloads.push({
          name: item.name,
          content,
        });
      }

      const cleanIterations = Math.max(1, Math.floor(Number(iterations) || 30));
      const batch = await invoke<BatchParseResult>("parse_many_texts", {
        files: payloads,
        iterations: cleanIterations,
      });

      const label = `Batch Upload (${batch.files.length} parsed${batch.errors.length > 0 ? `, ${batch.errors.length} failed` : ""})`;
      lastBatchResult = batch;
      lastBatchLabel = label;
      onParsedBatch(label, batch);
    } catch (err) {
      queueError = typeof err === "string" ? err : String(err);
    } finally {
      isParsingQueue = false;
    }
  }

  async function handleParseLocalPath() {
    pathError = null;
    queueError = null;

    const trimmed = localPath.trim();
    if (!trimmed) {
      pathError = "Enter a local file or directory path to parse.";
      return;
    }

    isParsingPath = true;
    try {
      const cleanIterations = Math.max(1, Math.floor(Number(iterations) || 30));
      const batch = await invoke<BatchParseResult>("parse_path", {
        path: trimmed,
        iterations: cleanIterations,
      });

      const label = `Local Path: ${trimmed} (${batch.files.length} parsed)`;
      lastBatchResult = batch;
      lastBatchLabel = label;
      onParsedBatch(label, batch);
    } catch (err) {
      pathError = typeof err === "string" ? err : String(err);
    } finally {
      isParsingPath = false;
    }
  }
</script>

<div class="space-y-5">
  <!-- Section 1: Upload / Drop Multiple Files -->
  <section class="border border-neutral-200 bg-white p-5 rounded space-y-4">
    <div class="flex flex-wrap items-center justify-between gap-3">
      <div>
        <h2 class="text-base font-semibold text-neutral-900">Upload Text Files</h2>
        <p class="text-xs text-neutral-600 mt-0.5">
          Select or drag and drop multiple SpaceFae text files (<code class="font-mono">.sfae</code>, <code class="font-mono">.txt</code>, <code class="font-mono">.fae</code>, <code class="font-mono">.sf</code>, <code class="font-mono">.md</code>) up to 10 MB each.
        </p>
      </div>

      <div class="flex items-center gap-2">
        <label for="many-iterations" class="text-xs font-medium text-neutral-700">
          Iterations (N):
        </label>
        <input
          id="many-iterations"
          type="number"
          min="1"
          max="10000"
          value={iterations}
          oninput={(e) => {
            const v = parseInt(e.currentTarget.value, 10);
            if (!Number.isNaN(v) && v >= 1) onUpdateIterations(v);
          }}
          class="px-2.5 py-1 text-sm border border-neutral-300 rounded bg-white text-neutral-900 w-24 focus:outline-none focus:border-neutral-600"
        />
      </div>
    </div>

    <!-- Hidden File & Folder Inputs -->
    <input
      bind:this={fileInputEl}
      type="file"
      multiple
      accept=".txt,.sfae,.fae,.sf,.md,text/plain"
      onchange={handleFileInputChange}
      class="hidden"
    />
    <input
      bind:this={folderInputEl}
      type="file"
      webkitdirectory
      multiple
      onchange={handleFileInputChange}
      class="hidden"
    />

    <!-- Dropzone -->
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div
      ondragover={(e) => {
        e.preventDefault();
        isDragging = true;
      }}
      ondragleave={() => {
        isDragging = false;
      }}
      ondrop={handleDrop}
      class="border-2 border-dashed rounded p-6 text-center transition-colors {isDragging
        ? 'border-neutral-700 bg-neutral-100'
        : 'border-neutral-300 bg-neutral-50'}"
    >
      <p class="text-sm text-neutral-700 font-medium">
        Drag and drop text files here, or choose files below
      </p>
      <p class="text-xs text-neutral-500 mt-1">
        Maximum 10 MB per file · Parses and benchmarks all uploaded files
      </p>
      <div class="mt-4 flex flex-wrap items-center justify-center gap-2">
        <button
          type="button"
          onclick={() => fileInputEl?.click()}
          class="px-3 py-1.5 text-xs font-medium bg-neutral-900 text-white rounded hover:bg-neutral-800 cursor-pointer"
        >
          Select Files...
        </button>
        <button
          type="button"
          onclick={() => folderInputEl?.click()}
          class="px-3 py-1.5 text-xs font-medium border border-neutral-300 bg-white text-neutral-800 rounded hover:bg-neutral-100 cursor-pointer"
        >
          Select Folder...
        </button>
        <button
          type="button"
          onclick={addSampleFilesToQueue}
          class="px-3 py-1.5 text-xs font-medium border border-neutral-300 bg-white text-neutral-700 rounded hover:bg-neutral-100 cursor-pointer"
        >
          Queue 3 Sample Files
        </button>
      </div>
    </div>

    <!-- Queued Files List -->
    {#if queuedFiles.length > 0}
      <div class="border border-neutral-200 rounded overflow-hidden">
        <div class="px-3.5 py-2 bg-neutral-50 border-b border-neutral-200 flex items-center justify-between">
          <span class="text-xs font-semibold text-neutral-800">
            Queued Files ({queuedFiles.length})
          </span>
          <div class="flex items-center gap-2">
            <button
              type="button"
              onclick={clearQueue}
              class="px-2 py-1 text-xs text-neutral-600 hover:text-neutral-900 cursor-pointer"
            >
              Clear Queue
            </button>
            <button
              type="button"
              onclick={handleParseUploadedFiles}
              disabled={isParsingQueue}
              class="px-3 py-1 text-xs font-medium bg-neutral-900 text-white rounded hover:bg-neutral-800 disabled:opacity-50 cursor-pointer"
            >
              {isParsingQueue ? "Parsing Batch..." : `Parse Uploaded Files (${queuedFiles.length})`}
            </button>
          </div>
        </div>
        <ul class="divide-y divide-neutral-200 max-h-60 overflow-y-auto text-xs">
          {#each queuedFiles as q (q.id)}
            <li class="px-3.5 py-2 flex items-center justify-between hover:bg-neutral-50">
              <div class="flex items-center gap-2 truncate">
                <span class="font-mono text-neutral-900 truncate">{q.name}</span>
                <span class="text-neutral-500">({formatBytes(q.sizeBytes)})</span>
              </div>
              <button
                type="button"
                onclick={() => removeQueuedFile(q.id)}
                class="text-neutral-500 hover:text-red-700 px-1.5 py-0.5 cursor-pointer"
              >
                Remove
              </button>
            </li>
          {/each}
        </ul>
      </div>
    {/if}

    {#if queueError}
      <div class="border border-red-300 bg-red-50 p-3 rounded text-xs text-red-900 font-mono">
        {queueError}
      </div>
    {/if}
  </section>

  <!-- Section 2: Parse Local File or Directory Path directly via Rust std::fs (FIO-03) -->
  <section class="border border-neutral-200 bg-white p-5 rounded space-y-3">
    <div>
      <h2 class="text-sm font-semibold text-neutral-900">
        Parse Local File or Directory Path
      </h2>
      <p class="text-xs text-neutral-600 mt-0.5">
        Alternatively, enter a local file or directory path on disk to parse directly via Rust <code class="font-mono">std::fs</code>.
      </p>
    </div>

    <div class="flex flex-wrap items-center gap-2">
      <input
        type="text"
        bind:value={localPath}
        placeholder=".agents/scratch/samples or /path/to/document.sfae"
        class="px-3 py-1.5 text-xs font-mono border border-neutral-300 rounded bg-white text-neutral-900 flex-1 min-w-[260px] focus:outline-none focus:border-neutral-600"
      />
      <button
        type="button"
        onclick={handleParseLocalPath}
        disabled={isParsingPath}
        class="px-3.5 py-1.5 text-xs font-medium bg-neutral-900 text-white rounded hover:bg-neutral-800 disabled:opacity-50 cursor-pointer"
      >
        {isParsingPath ? "Parsing Path..." : "Parse Local Path"}
      </button>
    </div>

    {#if pathError}
      <div class="border border-red-300 bg-red-50 p-3 rounded text-xs text-red-900 font-mono">
        {pathError}
      </div>
    {/if}
  </section>

  <!-- Section 3: Most Recent Batch Summary & Per-File Errors -->
  {#if lastBatchResult}
    <section class="border border-neutral-300 bg-white p-4 rounded space-y-3">
      <div class="flex flex-wrap items-center justify-between gap-3">
        <div>
          <div class="text-sm font-semibold text-neutral-900">
            {lastBatchLabel}
          </div>
          {#if lastBatchResult.files.length > 0}
            <div class="text-xs text-neutral-600 mt-0.5">
              Aggregate Unoptimized Mean:
              <span class="font-mono font-medium">
                {formatUsShort(lastBatchResult.aggregate_benchmark.unoptimized_stats.mean_us)}
              </span>
              · Aggregate Optimized Mean:
              <span class="font-mono font-medium">
                {formatUsShort(lastBatchResult.aggregate_benchmark.optimized_stats.mean_us)}
              </span>
              · Overall Speedup:
              <span class="font-mono font-semibold text-neutral-900">
                {lastBatchResult.aggregate_benchmark.comparison.speedup_ratio.toFixed(2)}×
              </span>
            </div>
          {/if}
        </div>

        {#if lastBatchResult.files.length > 0}
          <div class="flex items-center gap-2">
            <button
              type="button"
              onclick={() => onNavigate("files")}
              class="px-3 py-1 text-xs font-medium border border-neutral-300 bg-white text-neutral-800 rounded hover:bg-neutral-50 cursor-pointer"
            >
              View Parsed Files ({lastBatchResult.files.length})
            </button>
            <button
              type="button"
              onclick={() => onNavigate("results")}
              class="px-3 py-1 text-xs font-medium bg-neutral-900 text-white rounded hover:bg-neutral-800 cursor-pointer"
            >
              View Timing Results
            </button>
          </div>
        {/if}
      </div>

      {#if lastBatchResult.errors.length > 0}
        <div class="border border-red-200 bg-red-50 p-3 rounded space-y-1.5">
          <div class="text-xs font-semibold text-red-900">
            Files with Syntax or I/O Errors ({lastBatchResult.errors.length})
          </div>
          <ul class="space-y-1 text-xs font-mono text-red-800">
            {#each lastBatchResult.errors as err}
              <li>
                <span class="font-semibold">{err.name}:</span> {err.message}
              </li>
            {/each}
          </ul>
        </div>
      {/if}
    </section>
  {/if}
</div>
