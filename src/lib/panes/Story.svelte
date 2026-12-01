<script lang="ts">
  import type { NodeDetail } from "../bridge";
  import { render, linkTarget } from "../markdown";

  let {
    detail,
    titles,
    onnavigate,
    onanchor,
  }: {
    detail: NodeDetail;
    titles: Map<string, string>;
    onnavigate: (id: string) => void;
    onanchor: (path: string, symbol: string | null) => void;
  } = $props();

  const html = $derived(render(detail.story, (id) => titles.get(id)));

  function onclick(event: MouseEvent) {
    const target = linkTarget(event);
    if (target) {
      event.preventDefault();
      onnavigate(target);
    }
  }
</script>

<article class="story scroll">
  <header>
    <div class="kind">{detail.kind}{detail.tags.length ? ` · ${detail.tags.join(" · ")}` : ""}</div>
    <h1>{detail.title}</h1>
    {#if detail.summary}
      <p class="summary">{detail.summary}</p>
    {/if}
  </header>

  <!-- eslint-disable-next-line svelte/no-at-html-tags -- markdown-it with html:false -->
  <div class="prose" role="document" onclick={onclick}>{@html html}</div>

  <section class="anchors">
    <div class="kind">Where this lives</div>
    {#each detail.anchors as anchor (anchor.path + (anchor.symbol ?? ""))}
      <button class="anchor" onclick={() => onanchor(anchor.path, anchor.symbol)}>
        <span class="path">{anchor.path}</span>
        {#if anchor.symbol}<span class="sym">{anchor.symbol}</span>{/if}
        {#if anchor.planned}<span class="planned">planned</span>{/if}
      </button>
    {:else}
      <p class="none">No anchor. A domain is a grouping, not a file.</p>
    {/each}
  </section>

  {#if detail.children.length}
    <section class="children">
      <div class="kind">Inside</div>
      {#each detail.children as child (child.id)}
        <button class="child" onclick={() => onnavigate(child.id)}>
          <span class="ct">{child.title}</span>
          <span class="ck">{child.kind}</span>
        </button>
      {/each}
    </section>
  {/if}
</article>

<style>
  .story {
    padding: 26px 28px 40px;
    max-width: 46em;
  }

  header {
    margin-bottom: 20px;
    padding-bottom: 16px;
    border-bottom: 1px solid var(--line);
  }

  h1 {
    font: 500 26px/1.2 var(--serif);
    letter-spacing: -0.01em;
    margin: 6px 0 8px;
  }

  .summary {
    margin: 0;
    font: italic 15px/1.5 var(--serif);
    color: var(--muted);
  }

  .anchors,
  .children {
    margin-top: 28px;
    padding-top: 14px;
    border-top: 1px solid var(--line);
  }

  .anchor,
  .child {
    display: flex;
    align-items: baseline;
    gap: 8px;
    width: 100%;
    text-align: left;
    padding: 6px 8px;
    margin: 2px 0;
    border-radius: var(--r);
    transition: background 120ms;
  }
  .anchor:hover,
  .child:hover {
    background: var(--paper-sunken);
  }

  .path {
    font: 12px var(--mono);
    color: var(--ink-soft);
  }
  .sym {
    font: 11px var(--mono);
    color: var(--accent);
  }
  .planned {
    font: 600 9px var(--sans);
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: var(--muted);
    border: 1px solid var(--line);
    border-radius: 999px;
    padding: 1px 6px;
  }
  .none {
    font: 13px var(--sans);
    color: var(--muted);
    margin: 4px 8px;
  }

  .ct {
    font: 13.5px var(--sans);
    color: var(--ink);
  }
  .ck {
    font: 10px var(--mono);
    color: var(--muted);
  }
</style>
