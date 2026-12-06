<script lang="ts">
  import type { EdgeDetail } from "../bridge";
  import { render } from "../markdown";

  /**
   * One connection.
   *
   * An arrow is the smallest claim the map makes — "this calls that" — and
   * until now it was the only claim with nothing behind it. The story here
   * is why the two are joined, which is usually the sentence a reader needs
   * before either node's own story makes sense.
   */
  let {
    edge,
    onselect,
    onanchor,
  }: {
    edge: EdgeDetail;
    onselect: (id: string) => void;
    onanchor: (path: string, symbol: string | null) => void;
  } = $props();

  const html = $derived(edge.story ? render(edge.story, () => undefined) : null);
</script>

<article class="edge scroll">
  <header>
    <div class="kind">connection · {edge.kind}</div>
    <h1>
      <button onclick={() => onselect(edge.from)}>{edge.from_title}</button>
      <span class="arrow">→</span>
      <button onclick={() => onselect(edge.to)}>{edge.to_title}</button>
    </h1>
    {#if edge.label}
      <p class="summary">{edge.label}</p>
    {/if}
    <!-- Two facts belong beside the arrow rather than in its story: when
         the path is taken, and how many of the far end it names. -->
    {#if edge.when || edge.cardinality}
      <dl class="facts">
        {#if edge.when}
          <dt>When</dt>
          <dd>{edge.when}</dd>
        {/if}
        {#if edge.cardinality}
          <dt>Holds</dt>
          <dd>
            {edge.cardinality === "many" ? "many" : "one"}{edge.optional ? ", may be none" : ""}
          </dd>
        {/if}
      </dl>
    {/if}
  </header>

  {#if html}
    <!-- eslint-disable-next-line svelte/no-at-html-tags -- markdown-it with html:false -->
    <div class="prose" role="document">{@html html}</div>
  {:else}
    <p class="none">
      No story on this arrow. Name it in the map and write <code>edges/&lt;id&gt;.md</code> beside
      it, and the reason appears here.
    </p>
  {/if}

  <!-- The code that decides the branch. A condition is not a thing of its
       own, so its evidence is the `if` that chooses it rather than the two
       ends in general: clicking this opens the file where the choice is
       made, at the line. -->
  <section class="anchors">
    <div class="kind">Decided in</div>
    {#each edge.anchors as anchor (anchor.path + (anchor.symbol ?? ""))}
      <button class="anchor" onclick={() => onanchor(anchor.path, anchor.symbol)}>
        <span class="path">{anchor.path}</span>
        {#if anchor.symbol}<span class="sym">{anchor.symbol}</span>{/if}
        {#if anchor.planned}<span class="planned">planned</span>{/if}
      </button>
    {:else}
      <p class="none">
        No anchor. When this relation has a branch of its own, name the code that tests it beside
        the edge in the map and the Code tab opens there.
      </p>
    {/each}
  </section>

  <section class="anchors">
    <div class="kind">Declared in</div>
    <p class="path">{edge.declared_in}</p>
  </section>
</article>

<style>
  .edge {
    padding: 26px 30px 40px;
    overflow-y: auto;
    height: 100%;
  }
  .facts {
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 4px 14px;
    margin: 14px 0 0;
    font: 12px var(--sans);
  }
  .facts dt {
    color: var(--muted);
    text-transform: uppercase;
    letter-spacing: 0.08em;
    font-size: 10px;
    padding-top: 2px;
  }
  .facts dd {
    margin: 0;
    color: var(--fg);
  }
  header {
    border-bottom: 1px solid var(--line);
    padding-bottom: 14px;
    margin-bottom: 20px;
  }
  .kind {
    font: 10px var(--mono);
    letter-spacing: 0.1em;
    text-transform: uppercase;
    color: var(--muted);
    margin-bottom: 6px;
  }
  h1 {
    font: 500 19px/1.35 var(--serif);
    margin: 0;
    color: var(--ink);
    display: flex;
    align-items: baseline;
    gap: 8px;
    flex-wrap: wrap;
  }
  h1 button {
    background: none;
    border: 0;
    padding: 0;
    font: inherit;
    color: inherit;
    cursor: pointer;
    border-bottom: 1px solid transparent;
  }
  h1 button:hover {
    border-bottom-color: var(--accent);
    color: var(--accent);
  }
  .arrow {
    color: var(--accent);
    font-family: var(--mono);
    font-size: 14px;
  }
  .summary {
    font: 13.5px/1.5 var(--serif);
    color: var(--muted);
    margin: 8px 0 0;
  }
  .prose {
    font: 15px/1.72 var(--serif);
    color: var(--ink-soft);
  }
  .none {
    font: 13px/1.6 var(--sans);
    color: var(--muted);
    background: var(--paper-sunken);
    border-radius: 8px;
    padding: 12px 14px;
  }
  .none code {
    font: 12px var(--mono);
    color: var(--ink-soft);
  }
  .anchors {
    margin-top: 26px;
    padding-top: 16px;
    border-top: 1px solid var(--line);
  }
  .anchor {
    display: flex;
    align-items: baseline;
    gap: 10px;
    width: 100%;
    text-align: left;
    background: none;
    border: 0;
    padding: 5px 0;
    font: inherit;
    color: inherit;
    cursor: pointer;
  }
  .anchor:hover .path,
  .anchor:hover .sym {
    color: var(--accent);
  }
  .sym {
    font: 11.5px var(--mono);
    color: var(--ink-soft);
  }
  .planned {
    font: 9.5px var(--mono);
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--muted);
    border: 1px solid var(--line);
    border-radius: 4px;
    padding: 1px 5px;
  }
  .path {
    font: 11.5px var(--mono);
    color: var(--muted);
    word-break: break-all;
    margin: 0;
  }
</style>
