<script lang="ts">
  import type { Slice } from "../bridge";

  let {
    data,
    selected = null,
    match = null,
    onselect,
    ondrill,
  }: {
    data: Slice;
    selected?: string | null;
    /** Ids a filter matched. Everything else dims but stays on screen. */
    match?: Set<string> | null;
    onselect: (id: string) => void;
    ondrill: (id: string) => void;
  } = $props();

  // The outline is the projection that never refuses: no layout, no
  // budget, every node in the slice, grouped by the first id segment.
  const groups = $derived.by(() => {
    const map = new Map<string, typeof data.nodes>();
    for (const node of data.nodes) {
      const key = node.id.split(".")[0];
      const list = map.get(key) ?? [];
      list.push(node);
      map.set(key, list);
    }
    return [...map.entries()];
  });
</script>

<div class="outline scroll">
  {#each groups as [group, nodes] (group)}
    <section>
      <h2>{group}<span>{nodes.length}</span></h2>
      {#each nodes as node (node.id)}
        <button
          class="row"
          class:selected={selected === node.id}
          class:dim={match !== null && !match.has(node.id)}
          onclick={() => (node.children > 0 ? ondrill(node.id) : onselect(node.id))}
        >
          <span class="state" data-state={node.state}></span>
          <span class="title">{node.title}</span>
          <span class="id">{node.id}</span>
          <span class="kind">{node.kind}</span>
          {#if node.children > 0}<span class="chev">›</span>{/if}
        </button>
      {/each}
    </section>
  {/each}
</div>

<style>
  .outline {
    flex: 1;
    min-width: 0;
    padding: 18px 22px 60px;
    background: var(--paper);
  }

  section {
    margin-bottom: 22px;
  }

  h2 {
    display: flex;
    align-items: baseline;
    gap: 8px;
    margin: 0 0 6px;
    font: 600 11px var(--sans);
    letter-spacing: 0.1em;
    text-transform: uppercase;
    color: var(--muted);
  }
  h2 span {
    font: 10px var(--mono);
    letter-spacing: 0;
    color: var(--line-strong);
  }

  .row {
    display: flex;
    align-items: baseline;
    gap: 10px;
    width: 100%;
    padding: 6px 8px;
    border-radius: var(--r);
    text-align: left;
    transition: background 120ms;
  }
  .row:hover {
    background: var(--paper-sunken);
  }
  .row.dim {
    opacity: 0.34;
  }
  .row.dim:hover {
    opacity: 1;
  }
  .row.selected {
    background: var(--accent-soft);
  }

  .state {
    width: 5px;
    height: 5px;
    border-radius: 50%;
    flex: none;
    background: var(--line-strong);
  }
  .state[data-state="added"] {
    background: var(--accent);
  }
  .state[data-state="changed"] {
    background: var(--warn);
  }

  .title {
    font: 14px var(--sans);
    color: var(--ink);
  }
  .id {
    font: 11px var(--mono);
    color: var(--muted);
  }
  .kind {
    margin-left: auto;
    font: 10px var(--mono);
    color: var(--muted);
  }
  .chev {
    font: 14px var(--sans);
    color: var(--muted);
  }
</style>
