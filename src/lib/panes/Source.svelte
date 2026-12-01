<script lang="ts">
  import { highlight, findAnchor } from "../highlight";

  let {
    path,
    symbol,
    text,
  }: { path: string; symbol: string | null; text: string } = $props();

  const lines = $derived(highlight(text));
  const anchorLine = $derived(findAnchor(lines, symbol));
  let body = $state<HTMLElement | null>(null);

  $effect(() => {
    if (!anchorLine || !body) return;
    // One scroll container holds the gutter and the text, so this scrolls
    // both. Two containers would drift apart on every wheel event.
    const target = body.querySelector<HTMLElement>(`[data-line="${anchorLine}"]`);
    if (target) body.scrollTop = target.offsetTop - body.clientHeight / 3;
  });
</script>

<div class="source">
  <header>
    <span class="path">{path}</span>
    {#if symbol}<span class="sym">{symbol}</span>{/if}
    <span class="meta">{lines.length} lines</span>
  </header>
  <div class="code scroll" bind:this={body}>
    <div class="gutter">
      {#each lines as line (line.number)}
        <div data-line={line.number} class:at={line.number === anchorLine}>{line.number}</div>
      {/each}
    </div>
    <!-- eslint-disable-next-line svelte/no-at-html-tags -- tokenizer escapes every token -->
    <pre>{@html lines.map((l) => `<span class="${l.number === anchorLine ? "at" : ""}">${l.html}</span>`).join("\n")}</pre>
  </div>
</div>

<style>
  .source {
    display: flex;
    flex-direction: column;
    min-height: 0;
    flex: 1;
  }

  header {
    display: flex;
    align-items: baseline;
    gap: 10px;
    padding: 10px 16px;
    border-bottom: 1px solid var(--line);
    background: var(--paper-raised);
  }

  .path {
    font: 12px var(--mono);
    color: var(--ink-soft);
  }
  .sym {
    font: 11px var(--mono);
    color: var(--accent);
  }
  .meta {
    margin-left: auto;
    font: 10.5px var(--mono);
    color: var(--muted);
  }

  .code {
    display: flex;
    flex: 1;
    min-height: 0;
    overflow: auto;
    background: var(--paper-raised);
    font: 12.5px/1.55 var(--mono);
  }

  .gutter {
    position: sticky;
    left: 0;
    background: var(--paper-raised);
    padding: 12px 8px 40px 14px;
    text-align: right;
    color: color-mix(in srgb, var(--muted) 60%, transparent);
    user-select: none;
    border-right: 1px solid var(--line);
    flex: none;
  }

  pre {
    margin: 0;
    padding: 12px 20px 40px 14px;
    overflow: visible;
    min-width: 0;
    color: var(--ink-soft);
    white-space: pre;
  }

  :global(.gutter .at) {
    color: var(--accent);
    font-weight: 600;
  }
  :global(pre .at) {
    background: var(--accent-soft);
    display: inline-block;
    width: 100%;
  }
  :global(pre .k) {
    color: #7a4a8c;
    font-style: normal;
  }
  :global(pre .s) {
    color: #4a6b3a;
    font-style: normal;
  }
  :global(pre .c) {
    color: var(--muted);
    font-style: italic;
  }
  :global(pre .n) {
    color: #96602a;
    font-style: normal;
  }
</style>
