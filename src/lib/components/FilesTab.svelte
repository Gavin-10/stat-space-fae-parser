<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import {
    formatBytes,
    formatUsShort,
    type ParsedDocumentResult,
    type TabId,
  } from "$lib/types";

  interface Props {
    parsedFiles: ParsedDocumentResult[];
    selectedFileIndex: number;
    onSelectFile: (idx: number) => void;
    onRemoveFile: (idx: number) => void;
    onClearAllFiles: () => void;
    onNavigate: (tab: TabId) => void;
  }

  let {
    parsedFiles,
    selectedFileIndex,
    onSelectFile,
    onRemoveFile,
    onClearAllFiles,
    onNavigate,
  }: Props = $props();

  let viewMode = $state<"styled" | "json">("styled");
  let highlightedRefId = $state<string | null>(null);
  let jsonCopied = $state(false);

  let saveJsonPath = $state("");
  let saveJsonStatus = $state<string | null>(null);
  let saveJsonError = $state<string | null>(null);
  let isSavingJson = $state(false);

  let selectedFile = $derived(
    parsedFiles[selectedFileIndex] ?? parsedFiles[0] ?? null
  );

  function toJsonFilename(name: string): string {
    const clean = name.split("/").pop() || name || "output";
    const dotIdx = clean.lastIndexOf(".");
    const stem = dotIdx > 0 ? clean.slice(0, dotIdx) : clean;
    return `${stem}.json`;
  }

  function jumpToReference(refId: string) {
    highlightedRefId = refId;
    const anchorId = `ast-ref-${refId}`;
    const el = document.getElementById(anchorId);
    if (el) {
      el.scrollIntoView({ behavior: "smooth", block: "center" });
    }
    setTimeout(() => {
      if (highlightedRefId === refId) {
        highlightedRefId = null;
      }
    }, 2400);
  }

  function handleDownloadJson(doc: ParsedDocumentResult) {
    const filename = toJsonFilename(doc.name);
    const blob = new Blob([doc.json], { type: "application/json;charset=utf-8" });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = filename;
    document.body.appendChild(a);
    a.click();
    document.body.removeChild(a);
    URL.revokeObjectURL(url);
  }

  async function handleSaveJsonToPath(doc: ParsedDocumentResult) {
    saveJsonStatus = null;
    saveJsonError = null;

    const target =
      saveJsonPath.trim() || `.agents/scratch/${toJsonFilename(doc.name)}`;

    isSavingJson = true;
    try {
      const writtenPath = await invoke<string>("save_text_file", {
        path: target,
        content: doc.json,
      });
      saveJsonStatus = `Saved JSON to ${writtenPath}`;
    } catch (err) {
      saveJsonError = typeof err === "string" ? err : String(err);
    } finally {
      isSavingJson = false;
    }
  }

  async function copyRawJson(doc: ParsedDocumentResult) {
    try {
      await navigator.clipboard.writeText(doc.json);
      jsonCopied = true;
      setTimeout(() => {
        jsonCopied = false;
      }, 1800);
    } catch {
      // Clipboard unavailable
    }
  }
</script>

{#if parsedFiles.length === 0}
  <section class="border border-neutral-200 bg-white p-8 rounded text-center space-y-3">
    <h2 class="text-base font-semibold text-neutral-900">No Parsed Files Yet</h2>
    <p class="text-sm text-neutral-600 max-w-md mx-auto">
      Parse a document in <strong>Parse Single</strong> or upload text files in
      <strong>Parse Many</strong> to inspect their styled JSON AST elements and raw JSON here.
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
  <div class="grid grid-cols-1 lg:grid-cols-12 gap-4 items-start">
    <!-- Left Sidebar: List of Parsed Files -->
    <aside class="lg:col-span-4 border border-neutral-200 bg-white rounded overflow-hidden">
      <div class="px-4 py-2.5 bg-neutral-50 border-b border-neutral-200 flex items-center justify-between">
        <span class="text-xs font-semibold text-neutral-800">
          Parsed Files ({parsedFiles.length})
        </span>
        <button
          type="button"
          onclick={onClearAllFiles}
          class="text-xs text-neutral-500 hover:text-red-700 cursor-pointer"
        >
          Clear All
        </button>
      </div>

      <ul class="divide-y divide-neutral-200 max-h-[70vh] overflow-y-auto">
        {#each parsedFiles as file, idx (file.name + "-" + idx)}
          {@const isSelected = idx === selectedFileIndex}
          <li
            class="group flex items-center justify-between px-3.5 py-2.5 text-left transition-colors {isSelected
              ? 'bg-neutral-900 text-white'
              : 'bg-white text-neutral-900 hover:bg-neutral-50'}"
          >
            <button
              type="button"
              onclick={() => {
                onSelectFile(idx);
                saveJsonStatus = null;
                saveJsonError = null;
              }}
              class="flex-1 text-left min-w-0 cursor-pointer"
            >
              <div class="font-mono text-xs font-semibold truncate">
                {file.name}
              </div>
              <div
                class="text-[11px] mt-0.5 flex flex-wrap items-center gap-x-2 {isSelected
                  ? 'text-neutral-300'
                  : 'text-neutral-500'}"
              >
                <span>{formatBytes(file.size_bytes)}</span>
                <span>·</span>
                <span>{file.ast.body.length} elements</span>
                <span>·</span>
                <span>
                  {formatUsShort(file.benchmark.optimized_stats.mean_us)} ({file.benchmark.comparison.speedup_ratio.toFixed(1)}×)
                </span>
              </div>
            </button>

            <button
              type="button"
              onclick={() => onRemoveFile(idx)}
              title="Remove file"
              class="ml-2 px-1.5 py-0.5 text-xs rounded cursor-pointer {isSelected
                ? 'text-neutral-300 hover:text-white hover:bg-neutral-800'
                : 'text-neutral-400 hover:text-red-700 hover:bg-neutral-100'}"
            >
              ×
            </button>
          </li>
        {/each}
      </ul>
    </aside>

    <!-- Main Content: Selected File Styled Elements / Raw JSON -->
    <div class="lg:col-span-8 space-y-4">
      {#if selectedFile}
        <!-- Top Action Bar -->
        <section class="border border-neutral-200 bg-white p-4 rounded space-y-3">
          <div class="flex flex-wrap items-center justify-between gap-3">
            <div>
              <div class="flex items-center gap-2">
                <h2 class="text-sm font-semibold font-mono text-neutral-900">
                  {selectedFile.name}
                </h2>
                <span class="text-xs px-1.5 py-0.5 bg-neutral-100 border border-neutral-200 rounded text-neutral-700 font-mono">
                  {formatBytes(selectedFile.size_bytes)}
                </span>
              </div>
              {#if selectedFile.source_path}
                <div class="text-xs text-neutral-500 font-mono mt-0.5">
                  Source: {selectedFile.source_path}
                </div>
              {/if}
            </div>

            <!-- View Mode Toggle -->
            <div class="flex items-center gap-2">
              <div class="inline-flex rounded border border-neutral-300 overflow-hidden text-xs">
                <button
                  type="button"
                  onclick={() => (viewMode = "styled")}
                  class="px-3 py-1 font-medium cursor-pointer {viewMode === 'styled'
                    ? 'bg-neutral-900 text-white'
                    : 'bg-white text-neutral-700 hover:bg-neutral-50'}"
                >
                  Styled Elements
                </button>
                <button
                  type="button"
                  onclick={() => (viewMode = "json")}
                  class="px-3 py-1 font-medium border-l border-neutral-300 cursor-pointer {viewMode === 'json'
                    ? 'bg-neutral-900 text-white'
                    : 'bg-white text-neutral-700 hover:bg-neutral-50'}"
                >
                  Raw JSON
                </button>
              </div>

              <button
                type="button"
                onclick={() => handleDownloadJson(selectedFile)}
                class="px-2.5 py-1 text-xs font-medium border border-neutral-300 bg-white text-neutral-800 rounded hover:bg-neutral-50 cursor-pointer"
              >
                Download .json
              </button>
            </div>
          </div>

          <!-- Save JSON to Local Disk Path (FIO-04 / UI-03) -->
          <div class="pt-2.5 border-t border-neutral-200 flex flex-wrap items-center gap-2">
            <label for="save-json-path" class="text-xs font-medium text-neutral-600">
              Save JSON to Path:
            </label>
            <input
              id="save-json-path"
              type="text"
              bind:value={saveJsonPath}
              placeholder={`.agents/scratch/${toJsonFilename(selectedFile.name)}`}
              class="px-2.5 py-1 text-xs font-mono border border-neutral-300 rounded bg-white text-neutral-900 flex-1 min-w-[220px] focus:outline-none focus:border-neutral-600"
            />
            <button
              type="button"
              onclick={() => handleSaveJsonToPath(selectedFile)}
              disabled={isSavingJson}
              class="px-2.5 py-1 text-xs font-medium bg-neutral-900 text-white rounded hover:bg-neutral-800 cursor-pointer"
            >
              {isSavingJson ? "Saving..." : "Save .json to Path"}
            </button>
          </div>

          {#if saveJsonStatus}
            <div class="text-xs text-emerald-800 bg-emerald-50 border border-emerald-200 px-3 py-1.5 rounded">
              {saveJsonStatus}
            </div>
          {/if}
          {#if saveJsonError}
            <div class="text-xs text-red-800 bg-red-50 border border-red-200 px-3 py-1.5 rounded">
              {saveJsonError}
            </div>
          {/if}
        </section>

        <!-- View Mode 1: Styled Paper Document -->
        {#if viewMode === "styled"}
          <article class="border border-neutral-200 bg-white rounded-sm shadow-xs px-8 py-10 sm:px-12 sm:py-12 space-y-6">
            <!-- Document Header: Title & Simple Authors -->
            <header class="border-b border-neutral-200 pb-5 space-y-2">
              <h1 class="text-2xl font-bold text-neutral-900 leading-tight">
                {selectedFile.ast.title}
              </h1>
              <div class="text-sm text-neutral-600">
                <span>By <strong class="font-medium text-neutral-900">{selectedFile.ast.head_author}</strong></span>
                {#if selectedFile.ast.other_authors.length > 0}
                  <span class="text-neutral-500">
                    , with {selectedFile.ast.other_authors.join(", ")}
                  </span>
                {/if}
              </div>
            </header>

            <!-- Document Body -->
            <div class="space-y-5 text-neutral-800">
              {#each selectedFile.ast.body as item}
                {#if "SecondaryTitle" in item}
                  {@const sec = item.SecondaryTitle}
                  {@const isHighlighted =
                    sec.reference_id !== null && highlightedRefId === sec.reference_id}
                  <h2
                    id={sec.reference_id ? `ast-ref-${sec.reference_id}` : undefined}
                    class="text-lg font-semibold text-neutral-900 pt-2 transition-colors {isHighlighted
                      ? 'bg-amber-50 -mx-2 px-2 py-1 rounded'
                      : ''}"
                  >
                    {sec.text}
                  </h2>
                {:else if "TertiaryTitle" in item}
                  {@const tert = item.TertiaryTitle}
                  {@const isHighlighted =
                    tert.reference_id !== null && highlightedRefId === tert.reference_id}
                  <h3
                    id={tert.reference_id ? `ast-ref-${tert.reference_id}` : undefined}
                    class="text-base font-medium text-neutral-800 pt-1 transition-colors {isHighlighted
                      ? 'bg-amber-50 -mx-2 px-2 py-1 rounded'
                      : ''}"
                  >
                    {tert.text}
                  </h3>
                {:else if "Paragraph" in item}
                  {@const par = item.Paragraph}
                  <div class="space-y-1">
                    <p class="text-sm text-neutral-800 leading-relaxed">
                      {par.text}
                    </p>
                    {#if par.link}
                      <div class="text-xs text-neutral-500 italic">
                        — {par.link.title}, {par.link.author}
                      </div>
                    {/if}
                  </div>
                {:else if "List" in item}
                  {@const ls = item.List}
                  {@const isHighlighted =
                    ls.reference_id !== null && highlightedRefId === ls.reference_id}
                  <div
                    id={ls.reference_id ? `ast-ref-${ls.reference_id}` : undefined}
                    class="space-y-1.5 transition-colors {isHighlighted
                      ? 'bg-amber-50 -mx-2 px-2 py-1.5 rounded'
                      : ''}"
                  >
                    {#if ls.title}
                      <div class="text-sm font-medium text-neutral-900">
                        {ls.title}
                      </div>
                    {/if}

                    {#if ls.ordered}
                      <ol class="list-decimal list-inside space-y-1 text-sm text-neutral-800 pl-2">
                        {#each ls.items as listItem}
                          <li>{listItem}</li>
                        {/each}
                      </ol>
                    {:else}
                      <ul class="list-disc list-inside space-y-1 text-sm text-neutral-800 pl-2">
                        {#each ls.items as listItem}
                          <li>{listItem}</li>
                        {/each}
                      </ul>
                    {/if}

                    {#if ls.link}
                      <div class="text-xs text-neutral-500 italic pt-0.5">
                        — {ls.link.title}, {ls.link.author}
                      </div>
                    {/if}
                  </div>
                {:else if "Reference" in item}
                  {@const refItem = item.Reference}
                  <p class="text-sm text-neutral-700">
                    <span class="text-neutral-400 mr-1">&rarr;</span>
                    <span>{refItem.text}</span>
                    <button
                      type="button"
                      onclick={() => jumpToReference(refItem.reference_id)}
                      class="ml-1 text-neutral-900 underline underline-offset-2 hover:text-neutral-600 cursor-pointer"
                    >
                      ({refItem.reference_id})
                    </button>
                  </p>
                {/if}
              {/each}
            </div>
          </article>
        {:else}
          <!-- View Mode 2: Formatted Raw JSON -->
          <section class="border border-neutral-200 bg-white rounded overflow-hidden">
            <div class="px-4 py-2 bg-neutral-50 border-b border-neutral-200 flex items-center justify-between">
              <span class="text-xs font-mono text-neutral-700">
                Serialized SpaceFaeFile JSON
              </span>
              <button
                type="button"
                onclick={() => copyRawJson(selectedFile)}
                class="px-2.5 py-1 text-xs font-medium border border-neutral-300 bg-white text-neutral-700 rounded hover:bg-neutral-50 cursor-pointer"
              >
                {jsonCopied ? "Copied!" : "Copy JSON"}
              </button>
            </div>
            <pre class="p-4 font-mono text-xs text-neutral-800 bg-neutral-50 overflow-x-auto max-h-[70vh] leading-relaxed">{selectedFile.json}</pre>
          </section>
        {/if}
      {/if}
    </div>
  </div>
{/if}
