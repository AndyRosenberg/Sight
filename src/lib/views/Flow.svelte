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
    /** `flow` nests by importance to what happens; `structure` by folder. */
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
  /** How tall the sentence at the top of the pane is, so fit can clear it. */
  let legend = $state(0);

  const byId = $derived(new Map(data.nodes.map((n) => [n.id, n])));

  /** How far apart two conditions leaving the same box are drawn. */
  const PILL_STEP = 20;
  /** The widest a condition is allowed to be before it is cut short. */
  const PILL_MAX = 236;
  /** A caption is as wide as its words, near enough. Guessing the width from
   *  the text keeps captions from being shoved around by space they do not
   *  take up, and keeps two short captions from being treated as one wide
   *  one. */
  const pillWidth = (text: string, story = false) =>
    Math.min(PILL_MAX, 6.0 * text.length + 26 + (story ? 11 : 0));
  /**
   * A condition is a caption on an arrow, so it needs an arrow. At a coarse
   * level both ends of an edge are the same box, and a caption for it would
   * land on top of the box it is about — where it would cover the title and
   * point at nothing. The condition waits one level down, where the edge has
   * two ends again.
   */
  const captioned = (e: SliceEdge) => Boolean(e.when) && e.from !== e.to;

  /**
   * The arrow that put a box inside another box. Drawing it would mean
   * drawing a line from a container to something already inside it, which
   * is the one thing the nesting already says. The relation is written on
   * the child instead, and its condition hangs above the child's title.
   */
  const nestedEdge = (from: SliceNode, to: SliceNode) =>
    layout === "flow" && to.inside === from.id;

  /**
   * What to open when a reader clicks an arrow.
   *
   * A coarse level draws one arrow between two boxes where the bundle may
   * declare the relation between two things inside them. The story was
   * written for the declared edge, so that is the edge to ask for: asking
   * for the pair of boxes finds nothing and shows an empty pane. When the
   * arrow merges several relations there is no single edge to open, and the
   * pair is the honest answer — nothing.
   */
  const declared = (e: SliceEdge): [string, string, string] => [
    e.source || e.from,
    e.target || e.to,
    e.kind,
  ];

  /** The number of conditions on screen, for the legend. */
  const conditions = $derived(data.edges.filter(captioned).length);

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

  /**
   * Fit the slice into the pane. Called whenever the shape changes.
   *
   * A story reads down the page, so this fits what it can and lets the rest
   * be one pan away. Shrinking a deep story until all of it fits turns the
   * one thing the picture is for — telling a reader what happens — into a
   * stamp nobody can read. The floor is where the smallest label on screen
   * stops being legible.
   *
   * The boxes the flow cannot reach are still drawn, but they sit apart,
   * and framing them too would shrink the story itself. Fitting is a
   * viewport choice, not a filter: nothing is removed, and a pan finds the
   * rest.
   *
   * A feature fits the same way. The parts it is about are the reason the
   * reader is here, and the rest of the system is context around them, so
   * the frame holds the story and the pale boxes stay one pan away.
   */
  function fit() {
    let on = layout === "flow" ? data.nodes.filter((n) => n.distance !== null) : data.nodes;
    if (on.some((n) => !n.in_feature)) {
      const story = on.filter((n) => n.in_feature);
      if (story.length) on = story;
    }
    const b = on.length ? frameOf(on) : data.bounds;
    if (!b.w || !b.h) return;
    const pad = 36;
    // The legend sits in the top-left corner, and a frame that put a box
    // under it would hide the first thing the story says. Fit measures the
    // sentence instead of guessing its height.
    const top = pad + legend;
    const roomW = Math.max(80, width - pad * 2);
    const roomH = Math.max(80, height - top - pad);
    // As small as it needs to be, never smaller than legible: below the
    // floor the labels stop being readable, and an unreadable picture of
    // the whole thing tells a reader less than a readable part of it.
    const k = Math.max(0.68, Math.min(roomW / b.w, roomH / b.h, 1.3));
    scale = k;
    // Fits across: centre it. Too wide: start at the left edge, which is
    // where a picture begins and where a pan can go back to.
    tx =
      b.w * k <= roomW
        ? pad + (roomW - b.w * k) / 2 - b.x * k
        : pad - b.x * k;
    // Short enough to fit: centre it. Longer: start at the top, where the
    // story starts.
    ty = b.h * k <= roomH ? top + (roomH - b.h * k) / 2 - b.y * k : top - b.y * k;
  }

  /** The rectangle around some boxes. */
  function frameOf(nodes: SliceNode[]) {
    let x0 = Infinity;
    let y0 = Infinity;
    let x1 = -Infinity;
    let y1 = -Infinity;
    for (const n of nodes) {
      x0 = Math.min(x0, n.x);
      y0 = Math.min(y0, n.y);
      x1 = Math.max(x1, n.x + n.w);
      y1 = Math.max(y1, n.y + n.h);
    }
    return { x: x0, y: y0, w: x1 - x0, h: y1 - y0 };
  }

  $effect(() => {
    // Reading these registers the dependency; fit on any change of shape,
    // including a flip to another story, which moves no box and adds none.
    void data;
    void data.level;
    void data.nodes.length;
    void data.origin;
    void data.direction;
    void width;
    void height;
    void legend;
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
  /**
   * An arrow goes down the page or around the side of it. The two are drawn
   * differently — a plain curve, or a bow through the margin — and every
   * reader of the geometry (the path, the point on it, the caption) has to
   * agree on which one it is, or the caption ends up on a line that is not
   * there.
   */
  const bowed = (from: SliceNode, to: SliceNode) => !(to.y > from.y + from.h + 16);

  function edgePath(from: SliceNode, to: SliceNode) {
    const x1 = from.x + from.w / 2;
    const y1 = from.y + from.h;
    const x2 = to.x + to.w / 2;
    const y2 = to.y;
    if (!bowed(from, to)) {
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
    const vertical = !bowed(from, to);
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
   *
   * The step is the pill's height plus a gap, not a number that looked
   * right: a caption drawn on a line is 10px tall, and five of them fanned
   * by 13px still touch.
   */
  const whenAt = $derived.by(() => {
    const groups = new Map<string, SliceEdge[]>();
    for (const e of data.edges) {
      if (!captioned(e)) continue;
      const from = byId.get(e.from);
      const to = byId.get(e.to);
      if (from && to && nestedEdge(from, to)) continue;
      const list = groups.get(e.from) ?? [];
      list.push(e);
      groups.set(e.from, list);
    }
    type Pill = { x: number; y: number; text: string; story: boolean; w: number };
    // The pill is drawn inside the scaled group, so the edge of the canvas
    // in layout units is the pane divided by the scale and shifted by the
    // pan. Clamping against zero instead would push a caption off the right
    // edge of any picture whose frame does not start at the origin.
    const left = -tx / scale + 6;
    const right = (width - tx) / scale - 6;
    const raw: { key: string; pill: Pill }[] = [];
    for (const list of groups.values()) {
      list.sort((a, b) => (byId.get(a.to)?.x ?? 0) - (byId.get(b.to)?.x ?? 0));
      list.forEach((e, i) => {
        const from = byId.get(e.from);
        const to = byId.get(e.to);
        if (!from || !to) return;
        const w = pillWidth(e.when ?? "", e.has_story);
        // The caption belongs on its own line, and a line crosses boxes on
        // its way across the page. Walking the curve for a clear spot keeps
        // the sentence next to the arrow it explains; the greedy pass below
        // then settles it against the other captions.
        //
        // An arrow down the page takes its caption at a third of the way,
        // written across the line. An arrow that bows out to the side takes
        // it at the widest point, written beside the line: the bow already
        // means "around the outside", and a caption sitting on the turn
        // would cover the boxes the bow was drawn to avoid.
        const side = bowed(from, to);
        const stops = side
          ? [0.5, 0.3, 0.2, 0.62, 0.38, 0.75, 0.85]
          : [0.3, 0.22, 0.38, 0.15, 0.45, 0.55];
        // Written across the line, or beside it. Across is the tighter
        // reading — the sentence is on the arrow — but it covers the middle
        // of whatever the arrow crosses. Beside keeps clear of the boxes and
        // costs a pane's width, so it is tried second and only when the
        // picture has room for it.
        const spots = stops.flatMap((t) => {
          const q = pointOnEdge(from, to, t);
          return [
            { x: q.x, y: q.y },
            { x: q.x + w / 2 + 6, y: q.y },
          ];
        });
        const p =
          spots.find((q) => !overBox(q.x, q.y, w) && q.x + w / 2 <= right) ??
          spots.find((q) => !overBox(q.x, q.y, w)) ??
          spots[0];
        raw.push({
          key: `${e.from}->${e.to}->${e.kind}`,
          pill: {
            x: p.x,
            y: p.y + (i - (list.length - 1) / 2) * PILL_STEP,
            text: e.when ?? "",
            story: e.has_story,
            w,
          },
        });
      });
    }

    // Two sources that meet at the same hub put their captions in the same
    // place, and fanning per source cannot see that. A greedy pass in
    // reading order settles it: anything that lands on a pill already
    // placed slides down until it does not.
    const placed = new Map<string, Pill>();
    const taken: Pill[] = [];
    raw.sort((a, b) => a.pill.x - b.pill.x || a.pill.y - b.pill.y);
    // A caption on a box is worse than no caption: it covers the title it is
    // sitting on and points at something the sentence is not about. So the
    // slide also clears the boxes, in the same greedy pass, because moving
    // off a pill can land on a box and moving off a box can land on a pill.
    const onBox = (p: Pill) => overBox(p.x, p.y, p.w);
    const crowded = (a: Pill, b: Pill) =>
      Math.abs(a.y - b.y) < PILL_STEP - 2 &&
      Math.abs(a.x - b.x) < (a.w + b.w) / 2 + 8;
    for (const { key, pill } of raw) {
      pill.x = Math.min(Math.max(pill.x, left + pill.w / 2), Math.max(left, right - pill.w / 2));
      // A caption settles near where it belongs or it does not settle at
      // all. Sliding it until nothing is in the way walks it down the page
      // and leaves it pointing at nothing, which is worse than a caption
      // that touches a border: a reader can still see what it is next to.
      const home = pill.y;
      let settled = false;
      // A caption that cannot sit where it belongs slides a little. The
      // ladder stops at four rows: further than that it is describing a
      // different part of the page than the arrow it came from.
      const ladder = [0, -PILL_STEP, PILL_STEP, -PILL_STEP * 2, PILL_STEP * 2, -PILL_STEP * 3, PILL_STEP * 3];
      for (const step of ladder) {
        pill.y = home + step;
        const hit = taken.find((o) => crowded(o, pill));
        if (!hit && !onBox(pill)) {
          settled = true;
          break;
        }
      }
      if (!settled) pill.y = home;
      taken.push(pill);
      placed.set(key, pill);
    }

    // A condition on containment belongs to the box it nests, so it hangs
    // just above that box's title, inside the band of the box that holds
    // it. Two conditions on the same box stack upward from there, because
    // the room above a title is the only room there is, and a stack of two
    // still reads as two.
    for (const e of data.edges) {
      if (!captioned(e)) continue;
      const from = byId.get(e.from);
      const to = byId.get(e.to);
      if (!from || !to || !nestedEdge(from, to)) continue;
      const w = pillWidth(e.when ?? "", e.has_story);
      const pill = {
        x: to.x + Math.max(w / 2, Math.min(PILL_MAX, to.w) / 2),
        y: to.y - 10,
        text: e.when ?? "",
        story: e.has_story,
        w,
      };
      const floor = (byId.get(to.inside)?.y ?? to.y) + 6;
      for (let guard = 0; guard < 8; guard++) {
        const hit = taken.find((o) => crowded(o, pill));
        if (!hit || pill.y - PILL_STEP < floor) break;
        pill.y = hit.y - PILL_STEP;
      }
      taken.push(pill);
      placed.set(`${e.from}->${e.to}->${e.kind}`, pill);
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
   * Importance decides where a box goes, which is the point, but a reader
   * still wants to know that four of these are the core and three are the
   * window. A fixed palette indexed by the sorted domain list means the
   * same domain is the same colour on every level and in every session —
   * a colour that moved would be worse than no colour.
   */
  const DOMAIN_HUES = [212, 28, 148, 280, 96, 340, 190, 52];
  const domainOf = (id: string) => id.split(".")[0];
  const domains = $derived([...new Set(data.nodes.map((n) => domainOf(n.id)))].sort());
  const domainHue = (id: string) => DOMAIN_HUES[domains.indexOf(domainOf(id)) % DOMAIN_HUES.length];

  /**
   * True when the picture is a flow: boxes nest by importance, and the
   * outermost box is the story. `structure` nests by folder instead, and
   * the two nestings are different claims, so nothing here may assume one.
   */
  const nested = $derived(layout === "flow" && data.nodes.some((n) => n.distance !== null));
  /**
   * A box the flow never reaches. It stays on screen — a map that hides
   * things teaches a reader to distrust it — but it is not part of what
   * happens, and the picture says so before a reader traces an arrow to it.
   */
  const off = (id: string) => layout === "flow" && byId.get(id)?.distance === null;
  /** The boxes that hold other boxes, and what they hold. */
  const holds = $derived.by(() => {
    const m = new Map<string, string[]>();
    for (const n of data.nodes) {
      if (!n.inside) continue;
      const list = m.get(n.inside) ?? [];
      list.push(n.id);
      m.set(n.inside, list);
    }
    return m;
  });
  const apart = $derived(data.nodes.filter((n) => n.distance === null).length);
  /**
   * A caption on a box is worse than no caption: it covers the title it is
   * sitting on and points at something the sentence is not about.
   */
  const overBox = (x: number, y: number, w: number) =>
    data.nodes.find((n) => {
      // A container is the filing system, not a box with a face: only its
      // title band is something a caption can cover. Counting the whole
      // rectangle would say a caption inside the picture is on top of it,
      // which is true of every caption in a nested drawing.
      const container = layout === "structure" ? n.children > 0 : holds.has(n.id);
      const bottom = container ? n.y + 30 : n.y + n.h;
      return x + w / 2 > n.x && x - w / 2 < n.x + n.w && y + 12 > n.y && y - 12 < bottom;
    });

  /**
   * Parents before children, so a container's rectangle is painted under
   * what it holds. Reading order within a rank, which is what the eye does
   * anyway, and a stable sort keeps the picture still between renders.
   */
  const order = $derived(
    [...data.nodes].sort(
      (a, b) =>
        (a.distance ?? 99) - (b.distance ?? 99) ||
        a.y - b.y ||
        a.x - b.x ||
        a.id.localeCompare(b.id),
    ),
  );
  /**
   * A box that belongs to another story. The feature being read names the
   * parts it is about, and the rest of the system stays on the map at a
   * lower weight: a story that removed everything else would teach a reader
   * that the system is smaller than it is.
   */
  const outside = (id: string) => byId.get(id)?.in_feature === false;
  const lensed = $derived(data.nodes.some((n) => !n.in_feature));
  const originTitle = $derived(data.origin ? (byId.get(data.origin)?.title ?? data.origin) : "");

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
  <!-- One line, and only when there is something to explain. A dashed
       arrow has always meant "not always taken"; nothing said so. -->
  {#if nested}
    <p class="legend" bind:clientHeight={legend}>
      {#if data.direction === "bottom_up"}
        From the inside out: <strong>{originTitle || "the work"}</strong> is the work itself, and each box holds what it moves.
      {:else}
        From the outside in: <strong>{originTitle || "the surface"}</strong> is where the story starts, and each box holds what it needs.
      {/if}
      {#if apart > 0}
        The boxes apart are not in this flow.
      {/if}
    </p>
  {:else if lensed}
    <p class="legend" bind:clientHeight={legend}>
      Pale boxes belong to another story. Click one to read it, or pick a different story in the header.
    </p>
  {:else if conditions > 0}
    <p class="legend" bind:clientHeight={legend}>
      A dashed arrow carries a condition. Click the pill to read why.
    </p>
  {/if}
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
      <!-- Boxes, outside in. A box that holds other boxes is painted
           first, because a container painted after its children washes them
           out, which looks exactly like a filter and is not one. -->
      {#each order as n (n.id)}
        {@const isGroup = layout === "structure" ? n.children > 0 : holds.has(n.id)}
        {#if isGroup}
          <g
            class="node group"
            class:dim={(hot !== null && !hot.has(n.id)) || (match !== null && !match.has(n.id))}
            class:off={off(n.id)}
            class:outside={outside(n.id)}
            class:selected={selected === n.id}
            role="button"
            tabindex="0"
            aria-label="{n.title}, holds {layout === 'structure' ? n.children : (holds.get(n.id)?.length ?? 0)}"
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
            <rect x={n.x} y={n.y} width={n.w} height={n.h} rx={10} class="nest" />
            {#if n.state !== "unchanged"}
              <rect x={n.x} y={n.y} width={3} height={n.h} rx={1.5} fill={stateColor(n.state)} />
            {/if}
            <text class="label" x={n.x + 14} y={n.y + 22}>{n.title}</text>
            {#if n.via || n.internal > 0}
              <!-- A nested box has no room for an arrow to the box that
                   holds it, so the relation is written on it. In the filing
                   system there is no relation, and the same corner says how
                   much collapsed inside instead. When the relation has prose
                   of its own, the word is the way in: it is the only place
                   that edge is drawn. -->
              {@const nest = data.edges.find(
                (e) => e.to === n.id && e.from === n.inside && e.has_story,
              )}
              {#if nest}
                <g
                  class="via-link story"
                  role="button"
                  tabindex="0"
                  aria-label="How {n.title} got here. Open the story."
                  onpointerdown={(ev) => ev.stopPropagation()}
                  onclick={(ev) => {
                    ev.stopPropagation();
                    onedge?.(...declared(nest));
                  }}
                  onkeydown={(ev) => {
                    if (ev.key === "Enter" || ev.key === " ") {
                      ev.preventDefault();
                      ev.stopPropagation();
                      onedge?.(...declared(nest));
                    }
                  }}
                >
                  <text class="sub via" x={n.x + n.w - (isDoor(n) ? 30 : 14)} y={n.y + 22}>
                    {n.via}
                  </text>
                </g>
              {:else}
                <text class="sub via" x={n.x + n.w - (isDoor(n) ? 30 : 14)} y={n.y + 22}>
                  {n.via || `${n.internal} inside`}
                </text>
              {/if}
            {/if}
            {#if isDoor(n)}
              <!-- The chevron is the door, and it is the only thing that goes
                   in. Reading a box and opening it are different acts. -->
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
                <rect x={n.x + n.w - 22} y={n.y + 6} width={17} height={17} rx={4} />
                <text class="chev" x={n.x + n.w - 14} y={n.y + 19}>&rsaquo;</text>
              </g>
            {/if}
          </g>
        {:else}
          {@const expandable = isDoor(n)}
          {@const lonely = layout === "flow" && !linked.has(n.id)}
          <g
            class="node"
            class:dim={(hot !== null && !hot.has(n.id)) || (match !== null && !match.has(n.id))}
            class:off={off(n.id)}
            class:outside={outside(n.id)}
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
              {#if n.via}
                <tspan class="via-word">{n.via}</tspan>
                <tspan> · </tspan>
              {/if}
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
        {/if}
      {/each}

      <!-- Arrows after the boxes, so a link between two branches is not
           swallowed by the box it passes over. The arrow that nested a box
           is not drawn: containment already says it. -->
      {#each data.edges as e (e.from + "->" + e.to + e.kind)}
        {@const from = byId.get(e.from)}
        {@const to = byId.get(e.to)}
        {#if from && to && !nestedEdge(from, to)}
          {@const isHot = hot !== null && hot.has(e.from) && hot.has(e.to) &&
            (e.from === hovered || e.to === hovered || e.from === selected || e.to === selected)}
          {@const card = cardinalityMark(e)}
          <g
            class="edge-group"
            role="button"
            tabindex="-1"
            aria-label="{from.title} to {to.title}, {e.kind}{e.when ? `, when ${e.when}` : ''}{e.has_story ? ', with a story' : ''}"
            onpointerdown={(e) => e.stopPropagation()}
            onclick={() => onedge?.(...declared(e))}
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
              class:off={off(e.from) || off(e.to)}
              class:outside={outside(e.from) || outside(e.to)}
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

      <!-- Conditions last, in their own pass: they are captions on top of
           the drawing, and a box painted over one is a caption you cannot
           read. -->
      {#each data.edges as e (e.from + "->" + e.to + e.kind)}
        {@const when = whenAt.get(`${e.from}->${e.to}->${e.kind}`)}
        {#if when}
          {@const isHot = hot !== null && hot.has(e.from) && hot.has(e.to) &&
            (e.from === hovered || e.to === hovered || e.from === selected || e.to === selected)}
          <g
            class="when-pill"
            class:dim={hot !== null && !isHot}
            class:story={when.story}
            class:outside={outside(e.from) || outside(e.to)}
            transform="translate({when.x},{when.y})"
            role={when.story ? "button" : "group"}
            tabindex={when.story ? 0 : -1}
            aria-label={when.story ? `When ${when.text}. Open the story.` : `When ${when.text}`}
            onpointerdown={(ev) => ev.stopPropagation()}
            onclick={(ev) => {
              if (!when.story) return;
              ev.stopPropagation();
              onedge?.(...declared(e));
            }}
            onkeydown={(ev) => {
              if (!when.story) return;
              if (ev.key === "Enter" || ev.key === " ") {
                ev.preventDefault();
                onedge?.(...declared(e));
              }
            }}
          >
            <!-- HTML inside the SVG, because the browser already knows how
                 to cut a line at a word with an ellipsis and a hand-written
                 character budget would be a second, worse answer. -->
            <foreignObject
              x={-Math.min(PILL_MAX, pillWidth(when.text)) / 2}
              y={-9}
              width={Math.min(PILL_MAX, pillWidth(when.text))}
              height={18}
            >
              <div xmlns="http://www.w3.org/1999/xhtml" class="pill" title={when.text}>
                {when.text}
              </div>
            </foreignObject>
          </g>
        {/if}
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
    /* Arrows are drawn over the boxes, because a link between two branches
       is the interesting part and a box would otherwise swallow it. They
       stay quiet so the nesting is what a reader sees first. */
    opacity: 0.62;
    transition: opacity 140ms, stroke 140ms;
  }
  .edge.hot {
    opacity: 1;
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

  .legend {
    /* The walk's line names a start, and a start is worth reading. */
    position: absolute;
    top: 8px;
    left: 12px;
    margin: 0;
    font: 500 11px var(--sans);
    color: var(--muted);
    background: color-mix(in srgb, var(--paper) 88%, transparent);
    padding: 3px 8px;
    border-radius: 999px;
    pointer-events: none;
    z-index: 1;
  }

  /* The pill is HTML, so its box is CSS. The SVG only positions it. */
  .when-pill {
    cursor: default;
  }
  .when-pill.story {
    cursor: pointer;
  }
  .when-pill .pill {
    box-sizing: border-box;
    display: block;
    width: max-content;
    max-width: 236px;
    margin: 0 auto;
    padding: 1px 7px 2px;
    font: 500 10px/1.4 var(--sans);
    color: var(--ink-2, var(--fg));
    background: var(--paper);
    border: 1px solid var(--line);
    border-radius: 999px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .when-pill.story .pill {
    border-color: var(--line-strong);
  }
  /* A condition with prose behind it says so before the pointer arrives.
     The dot is the same mark an arrow uses, so one shape means one thing:
     there is something here to read. */
  .when-pill.story .pill::before {
    content: "";
    display: inline-block;
    width: 4px;
    height: 4px;
    margin-right: 5px;
    border-radius: 50%;
    background: var(--accent);
    vertical-align: middle;
  }
  .when-pill.story:hover .pill,
  .when-pill.story:focus-visible .pill {
    border-color: var(--accent);
    color: var(--accent);
  }
  .when-pill:focus-visible {
    outline: none;
  }

  .card {
    font: 600 10px var(--mono);
    fill: var(--muted);
    stroke: var(--paper);
    stroke-width: 3px;
    paint-order: stroke;
    pointer-events: none;
  }
  .when-pill.dim,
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
  /* Off the walk. Lighter than a dimmed neighbour, because it is not a
     neighbour at all: the arrows around it are dimmed with it. */
  .node.off,
  .edge.off {
    opacity: 0.24;
  }
  /* Not in the story being read. Same weight as a dimmed neighbour: both
     mean "not what you are reading now", and a third shade of pale would
     ask a reader to hold a legend in their head. */
  .node.outside,
  .edge.outside,
  .when-pill.outside {
    opacity: 0.4;
  }

  .box {
    fill: color-mix(in srgb, var(--dom, var(--line)) 5%, var(--paper-raised));
    stroke: var(--line);
    stroke-width: 1;
  }
  /* A box that holds other boxes. It is drawn under them, so its fill has
     to stay out of the way: a container that reads as heavy as a leaf
     makes the picture look like a grid of frames. */
  .nest {
    fill: color-mix(in srgb, var(--dom, var(--line)) 4%, var(--paper-sunken));
    stroke: var(--line-strong);
    stroke-width: 1;
  }
  .node.group:hover .nest {
    stroke: var(--accent);
  }
  .node.group.selected .nest {
    stroke: var(--accent);
    stroke-width: 2;
  }
  .sub.via {
    text-anchor: end;
    fill: var(--muted);
  }
  /* A relation with prose behind it looks like a link, because it is one:
     the nesting edge is never drawn as an arrow, so the word is the only
     door to its story. */
  .via-link.story .sub.via {
    pointer-events: auto;
    cursor: pointer;
    text-decoration: underline dotted;
    text-underline-offset: 2px;
  }
  .via-link.story:hover .sub.via,
  .via-link.story:focus-visible .sub.via {
    fill: var(--accent);
  }
  .via-link:focus-visible {
    outline: none;
  }
  .sub .via-word {
    fill: var(--ink-2, var(--muted));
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
