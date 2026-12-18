<script lang="ts">
  import { DEFAULT_SAMPLE_DOCUMENT } from "$lib/types";

  interface Props {
    sampleText: string;
    onLoadSampleToSingle: (text: string) => void;
  }

  let { sampleText, onLoadSampleToSingle }: Props = $props();
  let copied = $state(false);

  async function copySample() {
    try {
      await navigator.clipboard.writeText(sampleText || DEFAULT_SAMPLE_DOCUMENT);
      copied = true;
      setTimeout(() => {
        copied = false;
      }, 1800);
    } catch {
      // Fallback if clipboard is unavailable
    }
  }
</script>

<div class="space-y-6">
  <!-- Intro Header -->
  <section class="border border-neutral-200 bg-white p-5 rounded">
    <div class="flex flex-wrap items-start justify-between gap-4">
      <div>
        <h1 class="text-lg font-semibold text-neutral-900">
          SpaceFae Grammar &amp; AST Documentation
        </h1>
        <p class="mt-1 text-sm text-neutral-600 max-w-3xl">
          SpaceFae is a custom structured text format parsed into a typed Abstract Syntax Tree
          (<code class="px-1 py-0.5 bg-neutral-100 rounded text-xs font-mono">SpaceFaeFile</code>)
          and serialized to JSON. Every parse runs both the baseline unoptimized parser and the
          zero-copy optimized parser, verifying 100% AST equivalence while recording execution timings.
        </p>
      </div>
      <button
        type="button"
        onclick={() => onLoadSampleToSingle(sampleText || DEFAULT_SAMPLE_DOCUMENT)}
        class="px-3 py-1.5 text-sm font-medium bg-neutral-900 text-white rounded hover:bg-neutral-800 cursor-pointer"
      >
        Load Sample into Parse Single
      </button>
    </div>
  </section>

  <!-- Grammar Rules Reference Table / Cards -->
  <section class="border border-neutral-200 bg-white rounded overflow-hidden">
    <div class="px-5 py-3 border-b border-neutral-200 bg-neutral-50">
      <h2 class="text-sm font-semibold text-neutral-900">Grammar Rules Reference</h2>
    </div>

    <div class="divide-y divide-neutral-200 text-sm">
      <!-- Rule 1: Head Author -->
      <div class="p-4 grid grid-cols-1 md:grid-cols-3 gap-3">
        <div>
          <span class="font-medium text-neutral-900">1. Head Author</span>
          <span class="ml-2 text-xs px-1.5 py-0.5 bg-neutral-100 text-neutral-700 rounded border border-neutral-200">
            Mandatory · Line 1
          </span>
          <p class="text-xs text-neutral-500 mt-1">
            Maps to <code class="font-mono">ast.head_author</code>
          </p>
        </div>
        <div class="md:col-span-2 space-y-1.5">
          <p class="text-neutral-700">
            The first non-empty line of the document must specify the single head author wrapped in
            <code class="px-1 py-0.5 bg-neutral-100 rounded font-mono text-xs">-[ ... ]-</code>.
          </p>
          <pre class="p-2 bg-neutral-50 border border-neutral-200 rounded font-mono text-xs text-neutral-800">-[Some Head Author]-</pre>
        </div>
      </div>

      <!-- Rule 2: Sub-Authors -->
      <div class="p-4 grid grid-cols-1 md:grid-cols-3 gap-3">
        <div>
          <span class="font-medium text-neutral-900">2. Sub-Authors</span>
          <span class="ml-2 text-xs px-1.5 py-0.5 bg-neutral-100 text-neutral-600 rounded border border-neutral-200">
            Optional · Line 2
          </span>
          <p class="text-xs text-neutral-500 mt-1">
            Maps to <code class="font-mono">ast.other_authors</code>
          </p>
        </div>
        <div class="md:col-span-2 space-y-1.5">
          <p class="text-neutral-700">
            Immediately following the head author, optional comma-separated sub-authors may be enclosed in single dashes
            <code class="px-1 py-0.5 bg-neutral-100 rounded font-mono text-xs">- ... -</code>.
          </p>
          <pre class="p-2 bg-neutral-50 border border-neutral-200 rounded font-mono text-xs text-neutral-800">-Sub author one, two, three-</pre>
        </div>
      </div>

      <!-- Rule 3: Main Title -->
      <div class="p-4 grid grid-cols-1 md:grid-cols-3 gap-3">
        <div>
          <span class="font-medium text-neutral-900">3. Main Title</span>
          <span class="ml-2 text-xs px-1.5 py-0.5 bg-neutral-100 text-neutral-700 rounded border border-neutral-200">
            Mandatory · Exactly 1
          </span>
          <p class="text-xs text-neutral-500 mt-1">
            Maps to <code class="font-mono">ast.title</code>
          </p>
        </div>
        <div class="md:col-span-2 space-y-1.5">
          <p class="text-neutral-700">
            Enclosed in single pipe delimiters <code class="px-1 py-0.5 bg-neutral-100 rounded font-mono text-xs">| ... |</code>.
            May appear in any block position after the author header, must appear <strong>exactly once</strong> per file, and
            <strong>cannot</strong> have a trailing <code class="px-1 py-0.5 bg-neutral-100 rounded font-mono text-xs">`reference id`</code>.
          </p>
          <pre class="p-2 bg-neutral-50 border border-neutral-200 rounded font-mono text-xs text-neutral-800">|The main title of the document|</pre>
        </div>
      </div>

      <!-- Rule 4: Secondary & Tertiary Titles -->
      <div class="p-4 grid grid-cols-1 md:grid-cols-3 gap-3">
        <div>
          <span class="font-medium text-neutral-900">4. Secondary &amp; Tertiary Titles</span>
          <p class="text-xs text-neutral-500 mt-1">
            Maps to <code class="font-mono">SecondaryTitle</code> / <code class="font-mono">TertiaryTitle</code>
          </p>
        </div>
        <div class="md:col-span-2 space-y-1.5">
          <p class="text-neutral-700">
            Secondary titles use double pipes <code class="px-1 py-0.5 bg-neutral-100 rounded font-mono text-xs">|| ... ||</code>
            and tertiary titles use triple pipes <code class="px-1 py-0.5 bg-neutral-100 rounded font-mono text-xs">||| ... |||</code>.
            Both accept an optional trailing <code class="px-1 py-0.5 bg-neutral-100 rounded font-mono text-xs">`reference id`</code>.
          </p>
          <pre class="p-2 bg-neutral-50 border border-neutral-200 rounded font-mono text-xs text-neutral-800">||Secondary title|| `reference id`

|||Tertiary title|||</pre>
        </div>
      </div>

      <!-- Rule 5: Paragraphs -->
      <div class="p-4 grid grid-cols-1 md:grid-cols-3 gap-3">
        <div>
          <span class="font-medium text-neutral-900">5. Paragraphs &amp; Citations</span>
          <p class="text-xs text-neutral-500 mt-1">
            Maps to <code class="font-mono">Paragraph(&#123; text, link &#125;)</code>
          </p>
        </div>
        <div class="md:col-span-2 space-y-1.5">
          <p class="text-neutral-700">
            Body blocks are separated by two or more newlines (<code class="font-mono text-xs">\n\n</code>).
            Within a paragraph block, single newlines join lines with a single space. Curly braces
            <code class="px-1 py-0.5 bg-neutral-100 rounded font-mono text-xs">&#123;like this&#125;</code> are allowed inside paragraph text,
            and an optional citation line <code class="px-1 py-0.5 bg-neutral-100 rounded font-mono text-xs">[document title : author]</code> may appear on the last line.
            <strong>Note:</strong> Numbered patterns like <code class="px-1 py-0.5 bg-neutral-100 rounded font-mono text-xs">1.</code>, <code class="px-1 py-0.5 bg-neutral-100 rounded font-mono text-xs">2.</code>, <code class="px-1 py-0.5 bg-neutral-100 rounded font-mono text-xs">3.</code> (digits followed by a period) are forbidden in paragraphs.
          </p>
          <pre class="p-2 bg-neutral-50 border border-neutral-200 rounded font-mono text-xs text-neutral-800">Standard paragraphs and sentences are just typed.
One new line is not significant
&#123;also because returns are significant, curly braces inside paragraphs should be fine&#125;
[the title of the document : the author]</pre>
        </div>
      </div>

      <!-- Rule 6: Lists -->
      <div class="p-4 grid grid-cols-1 md:grid-cols-3 gap-3">
        <div>
          <span class="font-medium text-neutral-900">6. Lists</span>
          <p class="text-xs text-neutral-500 mt-1">
            Maps to <code class="font-mono">List(&#123; ordered, title, items, link, reference_id &#125;)</code>
          </p>
        </div>
        <div class="md:col-span-2 space-y-1.5">
          <p class="text-neutral-700">
            Starts with <code class="px-1 py-0.5 bg-neutral-100 rounded font-mono text-xs">&#123;optional header : ordered&#125;</code>,
            <code class="px-1 py-0.5 bg-neutral-100 rounded font-mono text-xs">&#123;optional header : unordered&#125;</code>,
            <code class="px-1 py-0.5 bg-neutral-100 rounded font-mono text-xs">&#123;ordered&#125;</code>, or
            <code class="px-1 py-0.5 bg-neutral-100 rounded font-mono text-xs">&#123;unordered&#125;</code> with an optional
            <code class="px-1 py-0.5 bg-neutral-100 rounded font-mono text-xs">`reference id`</code>.
            Followed by one or more <code class="px-1 py-0.5 bg-neutral-100 rounded font-mono text-xs">- item</code> lines and an optional trailing
            <code class="px-1 py-0.5 bg-neutral-100 rounded font-mono text-xs">[title : author]</code> citation line.
            Any other non-reference line after a list item before a double newline is a syntax error.
          </p>
          <pre class="p-2 bg-neutral-50 border border-neutral-200 rounded font-mono text-xs text-neutral-800">&#123;optional list header : ordered&#125; `reference id 2`
- some item
- another item
[list source document : list author]</pre>
        </div>
      </div>

      <!-- Rule 7: Points of Reference -->
      <div class="p-4 grid grid-cols-1 md:grid-cols-3 gap-3">
        <div>
          <span class="font-medium text-neutral-900">7. Point of Reference</span>
          <p class="text-xs text-neutral-500 mt-1">
            Maps to <code class="font-mono">Reference(&#123; text, reference_id &#125;)</code>
          </p>
        </div>
        <div class="md:col-span-2 space-y-1.5">
          <p class="text-neutral-700">
            Starts with <code class="px-1 py-0.5 bg-neutral-100 rounded font-mono text-xs">-&gt;</code> followed by descriptive text and a mandatory trailing
            <code class="px-1 py-0.5 bg-neutral-100 rounded font-mono text-xs">`reference id`</code>.
            The referenced ID must exist on a <code class="font-mono text-xs">SecondaryTitle</code>,
            <code class="font-mono text-xs">TertiaryTitle</code>, or <code class="font-mono text-xs">List</code> in the same document, and all defined IDs must be unique.
          </p>
          <pre class="p-2 bg-neutral-50 border border-neutral-200 rounded font-mono text-xs text-neutral-800">-&gt; The last type of element is a point of reference: `reference id`</pre>
        </div>
      </div>
    </div>
  </section>

  <!-- Complete Sample Document -->
  <section class="border border-neutral-200 bg-white rounded overflow-hidden">
    <div class="px-5 py-3 border-b border-neutral-200 bg-neutral-50 flex items-center justify-between">
      <div>
        <h2 class="text-sm font-semibold text-neutral-900">Complete Sample SpaceFae Document</h2>
        <p class="text-xs text-neutral-500">
          Valid document exercising all SpaceFae AST node types and cross-references.
        </p>
      </div>
      <div class="flex items-center gap-2">
        <button
          type="button"
          onclick={copySample}
          class="px-2.5 py-1 text-xs font-medium border border-neutral-300 bg-white text-neutral-700 rounded hover:bg-neutral-50 cursor-pointer"
        >
          {copied ? "Copied!" : "Copy Text"}
        </button>
        <button
          type="button"
          onclick={() => onLoadSampleToSingle(sampleText || DEFAULT_SAMPLE_DOCUMENT)}
          class="px-2.5 py-1 text-xs font-medium bg-neutral-900 text-white rounded hover:bg-neutral-800 cursor-pointer"
        >
          Load into Parse Single
        </button>
      </div>
    </div>
    <pre class="p-4 font-mono text-xs text-neutral-800 bg-neutral-50 overflow-x-auto leading-relaxed">{sampleText || DEFAULT_SAMPLE_DOCUMENT}</pre>
  </section>
</div>
