<script lang="ts">
  import type { Slice, SliceNode } from "../bridge";

  /**
   * The matrix: every node against every node.
   *
   * The flow answers "what talks to what". The matrix answers a question a
   * drawing cannot: where the block of coupling sits, and whether a group
   * of nodes is a module or a pile. A filled cell means the row depends on
   * the column, so a block below the diagonal is a cycle waiting to be
   * named, and a block above it is a layer doing its job.
   *
   * Nothing is filtered. Every node gets a row and a column, which is why
   * this is the projection that never lies about size — it just gets
   * smaller as the count grows, until the reader drills in.
   */
  let {
    data,
    selected = null,
    match = null,
    onselect,
    ondrill,
  }: {
    data: Slice;
    selected?: string | null;
    match?: Set<string> | null;
    onselect: (id: string) => void;
    ondrill: (id: string) => void;
  } = $props();

  const CELL = 22;
  const LABEL = 208;
  const HEAD = 96;

  // Reading order: group by the first id segment so a domain is a block,
  // then by id, so the same bundle always produces the same picture.
  const order = $derived(
    [...data.nodes].sort((a, b) => {
      const da = a.id.split(".")[0];
      const db = b.id.split(".")[0];
      return da === db ? a.id.localeCompare(b.id) : da.localeCompare(db);
    }),
  );

  const index = $derived(new Map(order.map((n, i) => [n.id, i])));

  /** Row → the columns it points at. */
  const cells = $derived.by(() => {
    const rows = new Map<string, Set<string>>();
    for (const e of data.edges) {
      if (e.from === e.to) continue;
      if (!index.has(e.from) || !index.has(e.to)) continue;
      const set = rows.get(e.from) ?? new Set<string>();
      set.add(e.to);
      rows.set(e.from, set);
    }
    return rows;
  });

  /** Contiguous runs of the same domain, so the blocks are labelled once. */
  const bands = $derived.by(() => {
    const out: { domain: string; from: number; to: number }[] = [];
    order.forEach((n, i) => {
      const domain = n.id.split(".")[0];
      const last = out[out.length - 1];
      if (last && last.domain === domain) last.to = i;
      else out.push({ domain, from: i, to: i });
    });
    return out;
  });

  const size = $derived(LABEL + HEAD + order.length * CELL);

  function activate(n: SliceNode) {
    if (n.has_children && n.children === 0) ondrill(n.id);
    else onselect(n.id);
  }

  const dim = (n: SliceNode) => match !== null && !match.has(n.id);
</script>

<div class="dsm scroll">
  <svg width={size} height={size} role="grid" aria-label="Dependency matrix">
    <!-- Column headers, rotated, because a 22px column cannot hold a word. -->
    {#each order as n, i (n.id)}
      <g class="head" class:dim={dim(n)}>
        <text
          transform="rotate(-60, {LABEL + i * CELL + 16}, {HEAD - 8})"
          x={LABEL + i * CELL + 16}
          y={HEAD - 8}
          role="button"
          tabindex="0"
          onclick={() => activate(n)}
          onkeydown={(e) => {
            if (e.key === "Enter" || e.key === " ") activate(n);
          }}>{n.title}</text
        >
      </g>
    {/each}

    {#each bands as band (band.domain)}
      {@const y = HEAD + band.from * CELL}
      {@const h = (band.to - band.from + 1) * CELL}
      <rect class="band" x={0} y={y - 2} width={size} height={h} />
      <text class="band-label" x={10} y={y + 12}>{band.domain}</text>
      <rect class="band-col" x={LABEL + band.from * CELL} y={HEAD - 4} width={h} height={8} />
    {/each}

    {#each order as n, i (n.id)}
      <g class="row" class:dim={dim(n)}>
        <text
          class="row-label"
          class:on={selected === n.id}
          x={LABEL - 10}
          y={HEAD + i * CELL + 15}
          text-anchor="end"
          role="button"
          tabindex="0"
          onclick={() => activate(n)}
          onkeydown={(e) => {
            if (e.key === "Enter" || e.key === " ") activate(n);
          }}>{n.title}</text
        >
        <rect
          class="self"
          x={LABEL + i * CELL}
          y={HEAD + i * CELL}
          width={CELL - 1}
          height={CELL - 1}
          rx={3}
        />
        {#each order as m, j (m.id)}
          {#if cells.get(n.id)?.has(m.id)}
            <rect
              class="cell"
              class:down={j < i}
              class:up={j > i}
              x={LABEL + j * CELL}
              y={HEAD + i * CELL}
              width={CELL - 1}
              height={CELL - 1}
              rx={3}
            >
              <title>{n.title} → {m.title}</title>
            </rect>
          {/if}
        {/each}
      </g>
    {/each}

    <line class="diag" x1={LABEL} y1={HEAD} x2={LABEL + order.length * CELL} y2={HEAD + order.length * CELL} />
  </svg>

  <div class="legend">
    <span class="key"><i class="up"></i> row depends on a later row</span>
    <span class="key"><i class="down"></i> row depends on an earlier row</span>
    <span class="key"><i class="self"></i> same node</span>
  </div>
</div>

<style>
  .dsm {
    flex: 1;
    min-width: 0;
    overflow: auto;
    padding: 12px 0 24px;
    background: var(--paper);
  }

  svg {
    display: block;
    overflow: visible;
  }

  .head text,
  .row-label {
    font: 10.5px var(--sans);
    fill: var(--ink-soft);
    cursor: pointer;
  }
  .head text:hover,
  .row-label:hover {
    fill: var(--accent);
  }
  .row-label.on {
    fill: var(--accent);
    font-weight: 600;
  }

  .band {
    fill: var(--paper-sunken);
    opacity: 0.55;
  }
  .band-label {
    font: 9.5px var(--mono);
    fill: var(--line-strong);
    letter-spacing: 0.09em;
    text-transform: uppercase;
  }
  .band-col {
    fill: var(--line);
  }

  .cell {
    fill: var(--edge);
  }
  .cell.up {
    fill: var(--accent);
    opacity: 0.55;
  }
  .cell.down {
    fill: var(--danger);
    opacity: 0.6;
  }
  .self {
    fill: var(--line);
  }

  .diag {
    stroke: var(--line-strong);
    stroke-dasharray: 2 3;
  }

  .dim {
    opacity: 0.3;
  }

  .legend {
    display: flex;
    gap: 16px;
    padding: 10px 20px 0;
    font: 10.5px var(--sans);
    color: var(--muted);
  }
  .key {
    display: flex;
    align-items: center;
    gap: 5px;
  }
  .key i {
    width: 9px;
    height: 9px;
    border-radius: 2px;
    display: inline-block;
  }
  .key i.up {
    background: var(--accent);
  }
  .key i.down {
    background: var(--danger);
  }
  .key i.self {
    background: var(--line);
  }
</style>
