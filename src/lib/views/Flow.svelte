<script lang="ts">
  import type { Slice, SliceEdge, SliceNode } from "../bridge";

  let {
    data,
    selected = null,
    match = null,
    onselect,
    ondrill,
    onedge,
    layout = "flow",
  }: {
    data: Slice;
    /** `flow` reads as a pipeline, `structure` as a filing system. */
    layout?: "flow" | "structure";
    selected?: string | null;
    /** Ids a filter matched. Everything else dims but stays on screen. */
    match?: Set<string> | null;
    onselect: (id: string) => void;
    ondrill: (id: string) => void;
    onedge?: (from: string, to: string, kind: string) => void;
  } = $props();

  let width = $state(800);
  let height = $state(600);
  let scale = $state(1);
  let tx = $state(0);
  let ty = $state(0);
  let hovered = $state<string | null>(null);
  let dragging = $state(false);

  const byId = $derived(new Map(data.nodes.map((n) => [n.id, n])));

  // A node is a neighbour of itself so hover never dims the thing under
  // the cursor.
  const hot = $derived.by(() => {
    const focus = hovered ?? selected;
    // A node selected at another level is not on this page. Dimming
    // everything for a box that is not drawn would read as a filter.
    if (!focus || !byId.has(focus)) return null;
    const set = new Set<string>([focus]);
    for (const e of data.edges) {
      if (e.from === focus) set.add(e.to);
      if (e.to === focus) set.add(e.from);
    }
    return set;
  });

  /** Fit the whole slice into the pane. Called whenever the shape changes. */
  function fit() {
    const b = data.bounds;
    if (!b.w || !b.h) return;
    const pad = 56;
    const k = Math.min((width - pad * 2) / b.w, (height - pad * 2) / b.h, 1.35);
    scale = k;
    tx = (width - b.w * k) / 2 - b.x * k;
    ty = (height - b.h * k) / 2 - b.y * k;
  }

  $effect(() => {
    // Reading these registers the dependency; fit on any change of shape.
    void data.level;
    void data.nodes.length;
    void width;
    void height;
    fit();
  });

  function onwheel(event: WheelEvent) {
    event.preventDefault();
    const k = Math.exp(-event.deltaY * 0.0015);
    const next = Math.min(3, Math.max(0.15, scale * k));
    // Zoom about the cursor, not the origin, or the picture slides away.
    const px = (event.offsetX - tx) / scale;
    const py = (event.offsetY - ty) / scale;
    tx = event.offsetX - px * next;
    ty = event.offsetY - py * next;
    scale = next;
  }

  let start = { x: 0, y: 0, tx: 0, ty: 0 };
  function ondown(event: PointerEvent) {
    if (event.button !== 0) return;
    dragging = true;
    start = { x: event.clientX, y: event.clientY, tx, ty };
    (event.currentTarget as Element).setPointerCapture(event.pointerId);
  }
  function onmove(event: PointerEvent) {
    if (!dragging) return;
    tx = start.tx + (event.clientX - start.x);
    ty = start.ty + (event.clientY - start.y);
  }
  function onup() {
    dragging = false;
  }

  /**
   * Edges leave the bottom and enter the top, because a rank is a moment:
   * time runs down the page, so a line that runs down the page is a line
   * that runs forward. A connection that goes backwards — a cycle, or two
   * nodes in the same rank — loops out to the side, where it reads as an
   * aside rather than as a step.
   */
  function edgePath(from: SliceNode, to: SliceNode) {
    const x1 = from.x + from.w / 2;
    const y1 = from.y + from.h;
    const x2 = to.x + to.w / 2;
    const y2 = to.y;
    if (y2 > y1 + 16) {
      const d = Math.max(24, (y2 - y1) * 0.45);
      return `M${x1},${y1} C${x1},${y1 + d} ${x2},${y2 - d} ${x2},${y2}`;
    }
    // Sideways or backwards: bow out to the right of both boxes.
    const bow = Math.max(from.x + from.w, to.x + to.w) + 36;
    const sy = from.y + from.h / 2;
    const ey = to.y + to.h / 2;
    return `M${from.x + from.w},${sy} C${bow},${sy} ${bow},${ey} ${to.x + to.w},${ey}`;
  }

  /** A point `t` along the curve `edgePath` would draw. */
  function pointOnEdge(from: SliceNode, to: SliceNode, t: number) {
    const vertical = to.y > from.y + from.h + 16;
    const x1 = vertical ? from.x + from.w / 2 : from.x + from.w;
    const y1 = vertical ? from.y + from.h : from.y + from.h / 2;
    const x2 = vertical ? to.x + to.w / 2 : to.x + to.w;
    const y2 = vertical ? to.y : to.y + to.h / 2;
    const bow = Math.max(from.x + from.w, to.x + to.w) + 36;
    const c1 = vertical ? { x: x1, y: y1 + Math.max(24, (y2 - y1) * 0.45) } : { x: bow, y: y1 };
    const c2 = vertical ? { x: x2, y: y2 - Math.max(24, (y2 - y1) * 0.45) } : { x: bow, y: y2 };
    const u = 1 - t;
    return {
      x: u * u * u * x1 + 3 * u * u * t * c1.x + 3 * u * t * t * c2.x + t * t * t * x2,
      y: u * u * u * y1 + 3 * u * u * t * c1.y + 3 * u * t * t * c2.y + t * t * t * y2,
    };
  }

  /**
   * Where each condition is written.
   *
   * Two branches leaving one node land at nearly the same height, so their
   * captions would sit on top of each other. Grouping by source and fanning
   * the offsets keeps every condition readable, and placing them near the
   * departure says what they are: a condition on leaving, not a name for
   * the box at the other end.
   */
  const whenAt = $derived.by(() => {
    const groups = new Map<string, SliceEdge[]>();
    for (const e of data.edges) {
      if (!e.when) continue;
      const list = groups.get(e.from) ?? [];
      list.push(e);
      groups.set(e.from, list);
    }
    const placed = new Map<string, { x: number; y: number; text: string }>();
    for (const list of groups.values()) {
      list.sort((a, b) => (byId.get(a.to)?.x ?? 0) - (byId.get(b.to)?.x ?? 0));
      list.forEach((e, i) => {
        const from = byId.get(e.from);
        const to = byId.get(e.to);
        if (!from || !to) return;
        const p = pointOnEdge(from, to, 0.45);
        placed.set(`${e.from}->${e.to}->${e.kind}`, {
          x: p.x,
          y: p.y + (i - (list.length - 1) / 2) * 13,
          text: e.when,
        });
      });
    }
    return placed;
  });

  /** `1`, `many`, and whether the far end may be absent. */
  const cardinalityMark = (e: SliceEdge) =>
    e.cardinality ? (e.optional ? (e.cardinality === "many" ? "0..*" : "0..1") : e.cardinality === "many" ? "*" : "1") : "";

  // A container whose children are already on screen is a group, not a
  // door: clicking it reads the domain, clicking it at the frontier goes in.
  const isDoor = (n: SliceNode) => n.has_children && n.children === 0;
  // Clicking a box reads it, always. The chevron is the door, because a
  // domain has a story like anything else and a single click should not
  // be the only way to lose it.
  const activate = (n: SliceNode) => onselect(n.id);

  const stateColor = (s: string) =>
    s === "added" ? "var(--accent)" : s === "changed" ? "var(--warn)" : "var(--line)";

  /**
   * Domains survive the flow layout as hue.
   *
   * The pipeline decides where a box goes, which is the point, but a reader
   * still wants to know that four of these are the core and three are the
   * window. A fixed palette indexed by the sorted domain list means the
   * same domain is the same colour on every level and in every session —
   * a colour that moved would be worse than no colour.
   */
  const DOMAIN_HUES = [212, 28, 148, 280, 96, 340, 190, 52];
  const domainOf = (id: string) => id.split(".")[0];
  const domains = $derived([...new Set(data.nodes.map((n) => domainOf(n.id)))].sort());
  const domainHue = (id: string) => DOMAIN_HUES[domains.indexOf(domainOf(id)) % DOMAIN_HUES.length];

  /** A box nothing points at and which points at nothing is not a step. */
  const linked = $derived.by(() => {
    const set = new Set<string>();
    for (const e of data.edges) {
      set.add(e.from);
      set.add(e.to);
    }
    return set;
  });
</script>

<div
  class="canvas"
  bind:clientWidth={width}
  bind:clientHeight={height}
  onwheel={onwheel}
  onpointerdown={ondown}
  onpointermove={onmove}
  onpointerup={onup}
  onpointercancel={onup}
  role="application"
  aria-label="Architecture flow"
>
  <svg {width} {height} style:cursor={dragging ? "grabbing" : "grab"}>
    <defs>
      <marker id="arrow" viewBox="0 0 8 8" refX="7" refY="4" markerWidth="7" markerHeight="7" orient="auto">
        <path d="M0,0 L8,4 L0,8 z" fill="var(--edge)" />
      </marker>
      <marker id="arrow-hot" viewBox="0 0 8 8" refX="7" refY="4" markerWidth="7" markerHeight="7" orient="auto">
        <path d="M0,0 L8,4 L0,8 z" fill="var(--edge-hot)" />
      </marker>
    </defs>

    <g transform="translate({tx},{ty}) scale({scale})">
      <!-- Hulls first. A hull painted after its children washes them out,
           which looks exactly like a filter and is not one. -->
      {#each data.nodes.filter((n) => n.children > 0) as n (n.id)}
        <g
          class="node"
          class:dim={(hot !== null && !hot.has(n.id)) || (match !== null && !match.has(n.id))}
          class:selected={selected === n.id}
          role="button"
          tabindex="0"
          onpointerdown={(e) => e.stopPropagation()}
          onpointerenter={() => (hovered = n.id)}
          onpointerleave={() => (hovered = null)}
          onclick={() => activate(n)}
          ondblclick={() => isDoor(n) && ondrill(n.id)}
          onkeydown={(e) => {
            if (e.key === "Enter") ondrill(n.id);
            else if (e.key === " ") activate(n);
          }}
        >
          <rect x={n.x} y={n.y} width={n.w} height={n.h} rx={10} class="hull" />
          <text class="hull-label" x={n.x + 12} y={n.y + 16}>{n.title}</text>
          {#if n.internal > 0}
            <text class="hull-count" x={n.x + n.w - 24} y={n.y + 16}>{n.internal} inside</text>
          {/if}
          {#if isDoor(n)}
            <!-- The chevron is the door, and it is the only thing that goes
                 in. Reading a domain and opening it are different acts. -->
            <g
              class="door"
              role="button"
              tabindex="-1"
              aria-label="Open {n.title}"
              onclick={(e) => {
                e.stopPropagation();
                ondrill(n.id);
              }}
            >
              <rect x={n.x + n.w - 20} y={n.y + 3} width={17} height={17} rx={4} />
              <text class="chev" x={n.x + n.w - 12} y={n.y + 16}>&rsaquo;</text>
            </g>
          {/if}
        </g>
      {/each}

      {#each data.edges as e (e.from + "->" + e.to + e.kind)}
        {@const from = byId.get(e.from)}
        {@const to = byId.get(e.to)}
        {#if from && to}
          {@const isHot = hot !== null && hot.has(e.from) && hot.has(e.to) &&
            (e.from === hovered || e.to === hovered || e.from === selected || e.to === selected)}
          {@const when = whenAt.get(`${e.from}->${e.to}->${e.kind}`)}
          {@const card = cardinalityMark(e)}
          <g
            class="edge-group"
            role="button"
            tabindex="-1"
            aria-label="{from.title} to {to.title}, {e.kind}{e.when ? `, when ${e.when}` : ''}{e.has_story ? ', with a story' : ''}"
            onpointerdown={(e) => e.stopPropagation()}
            onclick={() => onedge?.(e.from, e.to, e.kind)}
          >
            <!-- A 1px line is not a target. The invisible stroke is the
                 hit area, so an arrow can be clicked without aiming.
                 The pointerdown is stopped for the same reason a box stops
                 it: the canvas captures the pointer to pan, and a captured
                 pointer delivers the click to the canvas instead of here. -->
            <path class="edge-hit" d={edgePath(from, to)} />
            <path
              class="edge"
              class:dim={hot !== null && !isHot}
              class:hot={isHot}
              class:conditional={Boolean(e.when)}
              d={edgePath(from, to)}
              marker-end={isHot ? "url(#arrow-hot)" : "url(#arrow)"}
            />
            <!-- An arrow with prose gets a dot, so the reader knows there is
                 something to open before clicking. Placed past the halfway
                 point because a condition sits near the departure. -->
            {#if e.has_story}
              {@const dot = pointOnEdge(from, to, 0.72)}
              <circle class="story-dot" class:dim={hot !== null && !isHot} cx={dot.x} cy={dot.y} r="2.6" />
            {/if}
          </g>
          <!-- The condition belongs on the line, because it is a property
               of this path and not of either end. The halo is what makes
               text legible over a stroke without drawing a box. -->
          {#if when}
            <text class="when" class:dim={hot !== null && !isHot} x={when.x} y={when.y}>{when.text}</text>
          {/if}
          {#if card}
            <text
              class="card"
              class:dim={hot !== null && !isHot}
              x={to.x + to.w / 2 + 7}
              y={to.y - 3}
            >{card}</text>
          {/if}
          {#if isHot && e.count > 1}
            <text
              class="count"
              x={(from.x + from.w + to.x) / 2}
              y={(from.y + to.y) / 2 + from.h / 2 - 6}
            >{e.count}</text>
          {/if}
        {/if}
      {/each}

      {#each data.nodes.filter((n) => n.children === 0) as n (n.id)}
        {@const expandable = isDoor(n)}
        {@const lonely = layout === "flow" && !linked.has(n.id)}
        <g
          class="node"
          class:dim={(hot !== null && !hot.has(n.id)) || (match !== null && !match.has(n.id))}
          class:selected={selected === n.id}
          class:lonely
          style:--dom={layout === "flow" && n.depth > 1
            ? `hsl(${domainHue(n.id)} 34% 44%)`
            : "var(--line)"}
          role="button"
          tabindex="0"
          onpointerdown={(e) => e.stopPropagation()}
          onpointerenter={() => (hovered = n.id)}
          onpointerleave={() => (hovered = null)}
          onclick={() => activate(n)}
          ondblclick={() => expandable && ondrill(n.id)}
          onkeydown={(e) => {
            if (e.key === "Enter" && expandable) ondrill(n.id);
            else if (e.key === " " || e.key === "Enter") activate(n);
          }}
        >
          <rect x={n.x} y={n.y} width={n.w} height={n.h} rx={6} class="box" data-band={n.band} />
          {#if n.state !== "unchanged"}
            <rect x={n.x} y={n.y} width={3} height={n.h} rx={1.5} fill={stateColor(n.state)} />
          {/if}
          <text class="label" x={n.x + 12} y={n.y + 19}>{n.title}</text>
          <text class="sub" x={n.x + 12} y={n.y + 35}>
            {#if layout === "flow" && n.depth > 1}
              <tspan class="dom">{domainOf(n.id)}</tspan>
              <tspan> · {n.kind}</tspan>
            {:else}
              {n.kind}
            {/if}
            {n.internal > 0 ? ` · ${n.internal} inside` : ""}
          </text>
          {#if expandable}
            <g
              class="door"
              role="button"
              tabindex="-1"
              aria-label="Open {n.title}"
              onclick={(e) => {
                e.stopPropagation();
                ondrill(n.id);
              }}
            >
              <rect x={n.x + n.w - 20} y={n.y + 7} width={17} height={17} rx={4} />
              <text class="chev" x={n.x + n.w - 12} y={n.y + 20}>&rsaquo;</text>
            </g>
          {/if}
        </g>
      {/each}
    </g>
  </svg>

  <div class="hint">
    {data.nodes.length} {data.nodes.length === 1 ? "node" : "nodes"} · {data.edges.length} edges ·
    level {data.level}
    {#if !data.density.within_budget}
      <span class="dense">dense</span>
    {/if}
  </div>
</div>

<style>
  .canvas {
    position: relative;
    flex: 1;
    min-width: 0;
    background:
      radial-gradient(circle at 1px 1px, var(--line) 1px, transparent 0) 0 0 / 22px 22px,
      var(--paper);
    overflow: hidden;
  }

  svg {
    display: block;
    touch-action: none;
  }

  .edge {
    fill: none;
    stroke: var(--edge);
    stroke-width: 1.4;
    transition: opacity 140ms, stroke 140ms;
  }
  .edge.dim {
    opacity: 0.3;
  }
  .edge.hot {
    stroke: var(--edge-hot);
    stroke-width: 2;
  }

  .count {
    font: 600 10px var(--mono);
    fill: var(--accent);
    text-anchor: middle;
  }

  /* A path that is not always taken is drawn broken. The caption says
     when; the break says there is a when. */
  .edge.conditional {
    stroke-dasharray: 5 3;
  }

  .when {
    font: 500 10px var(--sans);
    fill: var(--ink-2, var(--fg));
    text-anchor: middle;
    dominant-baseline: middle;
    stroke: var(--paper);
    stroke-width: 3.5px;
    paint-order: stroke;
    pointer-events: none;
  }

  .card {
    font: 600 10px var(--mono);
    fill: var(--muted);
    stroke: var(--paper);
    stroke-width: 3px;
    paint-order: stroke;
    pointer-events: none;
  }
  .when.dim,
  .card.dim {
    opacity: 0.3;
  }

  .node {
    cursor: pointer;
    transition: opacity 140ms;
  }
  .node.dim {
    opacity: 0.42;
  }

  .hull {
    fill: color-mix(in srgb, var(--paper-sunken) 70%, transparent);
    stroke: var(--line-strong);
    stroke-width: 1;
    stroke-dasharray: 3 3;
  }
  .node:hover .hull {
    stroke: var(--accent);
  }
  .node.selected .hull {
    stroke: var(--accent);
    fill: var(--accent-soft);
  }

  .hull-label {
    font: 600 10px var(--sans);
    letter-spacing: 0.09em;
    text-transform: uppercase;
    fill: var(--muted);
    pointer-events: none;
  }
  .node.selected .hull-label {
    fill: var(--accent);
  }

  .hull-count {
    font: 9.5px var(--mono);
    fill: var(--line-strong);
    text-anchor: end;
    pointer-events: none;
  }

  .box {
    fill: color-mix(in srgb, var(--dom, var(--line)) 5%, var(--paper-raised));
    stroke: var(--line);
    stroke-width: 1;
  }
  .lonely .box {
    stroke-dasharray: 3 3;
    fill: var(--paper-raised);
  }
  .lonely .label {
    fill: var(--muted);
  }
  .sub .dom {
    fill: var(--dom, var(--muted));
  }
  .node:hover .box {
    stroke: var(--accent);
  }
  .node.selected .box {
    stroke: var(--accent);
    stroke-width: 2;
    fill: var(--accent-soft);
  }

  .label {
    font: 600 12.5px var(--sans);
    fill: var(--ink);
    pointer-events: none;
  }
  .sub {
    font: 10.5px var(--mono);
    fill: var(--muted);
    pointer-events: none;
  }
  .door rect {
    fill: transparent;
  }
  .door:hover rect {
    fill: var(--paper-sunken);
  }
  .door:hover .chev {
    fill: var(--accent);
  }
  .edge-hit {
    fill: none;
    stroke: transparent;
    stroke-width: 12;
    cursor: pointer;
  }
  /* A dot means the arrow has prose behind it. It is the only thing on the
     line that is not a fact about the graph. */
  .story-dot {
    fill: var(--accent);
    pointer-events: none;
    transition: opacity 140ms;
  }
  .story-dot.dim {
    opacity: 0.3;
  }
  .edge-group:hover .story-dot {
    fill: var(--edge-hot);
  }
  .edge-group:hover .edge {
    stroke: var(--accent);
  }
  .chev {
    font: 15px var(--sans);
    fill: var(--muted);
    pointer-events: none;
  }

  .hint {
    position: absolute;
    left: 14px;
    bottom: 12px;
    font: 11px var(--mono);
    color: var(--muted);
    background: color-mix(in srgb, var(--paper) 85%, transparent);
    padding: 3px 8px;
    border-radius: 4px;
  }
  .dense {
    color: var(--warn);
  }
</style>
