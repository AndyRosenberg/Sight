<script lang="ts">
  import { tick, untrack } from "svelte";
  import type { Slice, SliceEdge, SliceNode } from "../bridge";

  let {
    data,
    selected = null,
    match = null,
    onselect,
    ondrill,
    onedge,
  }: {
    data: Slice;
    selected?: string | null;
    /** Ids a filter matched. Everything else dims but stays on screen. */
    match?: Set<string> | null;
    onselect: (id: string) => void;
    ondrill: (id: string) => void;
    onedge?: (from: string, to: string, kind: string) => void;
  } = $props();

  /** Where the camera is, and the picture it is looking at. */
  interface Camera {
    k: number;
    x: number;
    y: number;
    frame: { x: number; y: number; w: number; h: number };
  }

  let width = $state(0);
  let height = $state(0);
  let scale = $state(1);
  let tx = $state(0);
  let ty = $state(0);
  let hovered = $state<string | null>(null);
  /** True once the camera has fitted a measured canvas. That fit is the one
   *  automatic zoom choice: afterwards moving to another map keeps the
   *  reader's zoom and only pans. */
  let fitted = false;
  /** A refetch of the same map is not a new place. Keep the camera still. */
  let cameraKey = "";
  let cameraFrame: Camera["frame"] | null = null;
  /** The camera the reader is being taken to. A move in flight animates
   *  toward this; reveal reads this rather than the drawn scale and offset,
   *  or a click during a glide would compute its destination from a
   *  half-finished camera. */
  let committed: Camera | null = null;
  /** A camera move in flight, cancelled by any pan or wheel. */
  let anim: number | null = null;
  /** Where that move is going, so a second request for the same place does
   *  not restart it. */
  let goal: Camera | null = null;

  /** Two cameras looking at the same place, within a pixel and a hair of
   *  zoom. */
  function near(a: Camera, b: Camera) {
    return Math.abs(a.k - b.k) < 0.002 && Math.abs(a.x - b.x) < 1 && Math.abs(a.y - b.y) < 1;
  }
  let dragging = $state(false);
  /** How tall the sentence at the top of the pane is, so fit can clear it. */
  let legend = $state(0);

  const byId = $derived(new Map(data.nodes.map((n) => [n.id, n])));

  /** The widest a condition is allowed to be before it wraps instead. A
   *  condition is a sentence, and a sentence cut short with an ellipsis is
   *  the one thing a reader cannot finish reading, so width is capped and
   *  height is not. */
  const PILL_MAX = 236;
  /** How tall one line of a condition is, including the border around it. */
  const PILL_LINE = 21;
  /** A first guess at a caption's width, used only until the caption has
   *  been drawn once. The browser is the honest measure of how wide a
   *  sentence is: it knows the font, where a line breaks, and which word it
   *  cannot split. A second copy of that arithmetic here would drift. */
  const pillWidth = (text: string, story = false) =>
    Math.min(PILL_MAX, 6.0 * text.length + 26 + (story ? 11 : 0));
  /** How many lines the words need. Wrapping beats truncating: "When the
   *  team has no seats left for a dem..." stops being a sentence, and a
   *  reader who has to click to finish reading a condition will not click. */
  const pillLines = (text: string) => Math.max(1, Math.ceil((6.0 * text.length + 26) / PILL_MAX));
  const pillHeight = (text: string) => pillLines(text) * PILL_LINE;

  /** What each caption actually measured when it was drawn, keyed by edge.
   *  Placement reads this; the effect below fills it. */
  let canvasEl = $state<HTMLDivElement>();
  let measured = new Map<string, { w: number; h: number }>();
  let sizes = $state(new Map<string, { w: number; h: number }>());
  const sizeOf = (key: string, text: string, story: boolean) =>
    sizes.get(key) ?? { w: pillWidth(text, story), h: pillHeight(text) };
  /** Height of one lane in a band: a line of text and the air around it. */
  /** How much room a caption may take, vertically, before it would be a
   *  paragraph rather than a label. */
  const PILL_ROOM = 96;
  /**
   * A condition is a caption on an arrow, so it needs two things: an arrow
   * with two ends, and a reader who is in the story it belongs to.
   *
   * At a coarse level both ends of an edge are the same box, and a caption
   * for it would land on the box it is about, cover the title, and point at
   * nothing. It waits one level down, where the edge has two ends again.
   *
   * And a condition on a dimmed relation is not part of the sentence being
   * read. Write every one of them at once and the page is a hundred words
   * about other people's features, which is how a picture stops being one.
   * The dashed wire stays, so the relation is still marked as not always
   * taken; only the words wait for the story they belong to.
   */
  const captioned = (e: SliceEdge) =>
    Boolean(e.when) &&
    e.from !== e.to &&
    byId.get(e.from)?.in_feature !== false &&
    byId.get(e.to)?.in_feature !== false;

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
  function fitCamera(zoom?: number): Camera | null {
    let on = data.nodes.filter((n) => n.distance !== null);
    if (on.some((n) => !n.in_feature)) {
      const story = on.filter((n) => n.in_feature);
      if (story.length) on = story;
    }
    const boxes = on.length ? frameOf(on) : data.bounds;
    if (!boxes.w || !boxes.h) return null;
    // A wire is part of the picture, but it may not stretch the frame. The
    // boxes are what the reader came to read, and a corridor that runs around
    // them would shrink the story to make room for an empty lane — which is
    // how five boxes ended up in the corner of a frame that was mostly lane.
    // So a wire contributes only the part of itself that lies near the boxes.
    const near = 56;
    const limit = {
      x: boxes.x - near,
      y: boxes.y - near,
      x1: boxes.x + boxes.w + near,
      y1: boxes.y + boxes.h + near,
    };
    let b = boxes;
    const framed = new Set(on.map((n) => n.id));
    for (const e of data.edges) {
      if (!framed.has(e.from) || !framed.has(e.to)) continue;
      const route = routes.get(ekey(e));
      if (!route) continue;
      for (const p of route.pts) {
        const x = Math.min(limit.x1, Math.max(limit.x, p.x));
        const y = Math.min(limit.y1, Math.max(limit.y, p.y));
        const x0 = Math.min(b.x, x);
        const y0 = Math.min(b.y, y);
        b = {
          x: x0,
          y: y0,
          w: Math.max(b.x + b.w, x) - x0,
          h: Math.max(b.y + b.h, y) - y0,
        };
      }
    }
    const r = room();
    // As small as it needs to be, but not so small that nothing can be read:
    // below the floor the titles stop being words and the picture becomes
    // decoration. A level too big for the pane is read by panning, which is
    // why the frame then starts at the top and centred — the story starts at
    // the top, and a reader who pans left and right stays on the chain.
    const k = zoom ?? Math.max(0.62, Math.min(r.w / b.w, r.h / b.h, 1.3));
    // Centre it, whether it fits or not: a story that starts off the left
    // edge of the pane looks like a picture that broke, and the middle of a
    // chain is a better place to start a pan from than its corner.
    const x = r.pad + (r.w - b.w * k) / 2 - b.x * k;
    // Short enough to fit: centre it. Longer: start at the top, where the
    // story starts. Leave room for the selection reveal's edge margin; if
    // the first box sits flush against the top, revealCamera would centre it
    // and push the whole reading down before the reader has done anything.
    const y =
      b.h * k <= r.h
        ? r.top + (r.h - b.h * k) / 2 - b.y * k
        : r.top + 32 - b.y * k;
    return { k, x, y, frame: b };
  }

  /**
   * Bring one box into the pane, and only when the frame does not hold it.
   *
   * Selecting a box in a story, or following a link to a part the frame left
   * at the bottom, has to end with that box on screen — otherwise the reader
   * has to hunt for the thing they just asked for. The scale does not change:
   * a picture that re-zooms under a click loses the place the reader was
   * keeping, which is the opposite of what the click was for.
   */
  function revealCamera(c: Camera, n: SliceNode): Camera {
    const r = room();
    const sx = c.x + n.x * c.k;
    const sy = c.y + n.y * c.k;
    const sw = n.w * c.k;
    const sh = n.h * c.k;
    const margin = 24;
    const holds =
      sx >= r.pad + margin &&
      sy >= r.top + margin &&
      sx + sw <= r.pad + r.w - margin &&
      sy + sh <= r.top + r.h - margin;
    if (holds) return c;
    // Aim for the middle of the pane, then pull back so the picture never
    // leaves a gap at the edge: the first row stays at the top and the last
    // row at the bottom, rather than both floating mid-pane.
    //
    // The pull-back is measured against the frame *and* the box, because a box
    // the frame does not hold is the case this function exists for: clamping
    // to the frame alone would centre the frame and leave the box off screen.
    const f = c.frame;
    const u = {
      x: Math.min(f.x, n.x),
      y: Math.min(f.y, n.y),
      w: Math.max(f.x + f.w, n.x + n.w) - Math.min(f.x, n.x),
      h: Math.max(f.y + f.h, n.y + n.h) - Math.min(f.y, n.y),
    };
    const uw = u.w * c.k;
    const uh = u.h * c.k;
    // The whole picture still fits, so there is nothing to scroll: centre the
    // picture, and the box is in it. When it does not fit, the box is what the
    // reader asked for, so the box is what gets the middle of the pane — a
    // reveal that left it against an edge would be a scroll, not a visit.
    const x =
      uw <= r.w
        ? r.pad + (r.w - uw) / 2 - u.x * c.k
        : r.pad + (r.w - sw) / 2 - n.x * c.k;
    const y =
      uh <= r.h
        ? r.top + (r.h - uh) / 2 - u.y * c.k
        : r.top + (r.h - sh) / 2 - n.y * c.k;
    return { ...c, x, y };
  }

  /** The room the picture has, under the sentence and inside the padding. */
  function room() {
    const pad = 36;
    // The legend sits in the top-left corner, and a frame that put a box
    // under it would hide the first thing the story says. Fit measures the
    // sentence instead of guessing its height.
    const top = pad + legend;
    return {
      pad,
      top,
      w: Math.max(80, width - pad * 2),
      h: Math.max(80, height - top - pad),
    };
  }

  /**
   * The one owner of the camera.
   *
   * A change of place moves rather than teleports, because a jump leaves the
   * reader to work out which box became which region. A pan or a wheel
   * cancels the move: the reader's hand outranks the animation.
   */
  function setCamera(c: Camera, animate: boolean) {
    committed = c;
    // A camera already on its way to this place stays on its way. Measuring a
    // caption moves a wire, which asks for the frame again a frame later; a
    // second call that snapped to the same numbers would cut the glide short
    // at the first step.
    if (anim && goal && near(goal, c)) return;
    if (anim) cancelAnimationFrame(anim);
    anim = null;
    goal = c;
    if (!animate) {
      scale = c.k;
      tx = c.x;
      ty = c.y;
      return;
    }
    const from = { k: scale, x: tx, y: ty };
    const t0 = performance.now();
    const step = (t: number) => {
      const p = Math.min(1, (t - t0) / 240);
      const e = 1 - (1 - p) ** 3;
      scale = from.k + (c.k - from.k) * e;
      tx = from.x + (c.x - from.x) * e;
      ty = from.y + (c.y - from.y) * e;
      anim = p < 1 ? requestAnimationFrame(step) : null;
    };
    anim = requestAnimationFrame(step);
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
    // These are the only reactive inputs. Camera state is read inside
    // `untrack`, so a pan or wheel cannot make this effect fit the map again.
    const slice = data;
    void slice.level;
    void slice.nodes.length;
    void slice.origin;
    void slice.direction;
    const id = selected;
    void width;
    void height;
    void legend;
    untrack(() => {
      const key = `${slice.level}:${slice.origin ?? ""}:${slice.direction}:${slice.nodes.length}`;
      const newMap = key !== cameraKey;
      if (newMap) {
        // The first map chooses a readable fit once the canvas has a real
        // size. Every later map keeps that zoom, including a level change:
        // the cards never change size under a reader who is only moving.
        if (!fitted && (width < 100 || height < 100 || legend <= 0)) return;
        const c = fitCamera(fitted && committed ? committed.k : undefined);
        if (!c) return;
        const n = id ? byId.get(id) : null;
        // Reveal from the fit itself, never from a glide's midpoint: the
        // selection can arrive while the first fit is still animating.
        const target = n ? revealCamera(c, n) : c;
        setCamera(target, fitted);
        fitted = true;
        cameraKey = key;
        cameraFrame = c.frame;
        return;
      }
      // A resize or a selection changes where we look, never how large the
      // cards are. Reveal from the camera we are heading to.
      const n = id ? byId.get(id) : null;
      if (n && committed) {
        const target = revealCamera(committed, n);
        if (!near(target, committed)) setCamera(target, true);
      }
    });
  });

  $effect(() => {
    // The browser is the honest measure of a sentence: it knows the font,
    // where a line breaks, and which word it cannot split. So each caption
    // draws itself and this reads back what it drew.
    //
    // This must not read the placement it feeds. Reading it would make the
    // effect depend on its own output, and a caption that moved because it
    // was measured would be measured again because it moved. So it depends on
    // the graph and the zoom, measures after paint, and settles in a pass or
    // two.
    void data.edges;
    void scale;
    if (!canvasEl) return;
    let passes = 0;
    const measure = async () => {
      await tick();
      if (!canvasEl) return;
      // A caption that is not on the page has no measurement, and a map that
      // forgot it would move it back in, which would measure it again, which
      // would move it out. So sizes only ever grow.
      const next = new Map(measured);
      for (const el of canvasEl.querySelectorAll<HTMLElement>(".when-pill .pill")) {
        const key = el.closest(".when-pill")?.getAttribute("data-key");
        if (!key) continue;
        const r = el.getBoundingClientRect();
        next.set(key, { w: r.width / scale, h: r.height / scale });
      }
      const moved = [...next].some(([k, v]) => {
        const old = measured.get(k);
        return !old || Math.abs(old.w - v.w) > 0.5 || Math.abs(old.h - v.h) > 0.5;
      });
      if (!moved) return;
      measured = next;
      sizes = next;
      // New sizes move captions, and a caption that has just appeared has
      // never been measured. Two more passes is enough for any picture.
      if (passes++ < 2) measure();
    };
    measure();
  });

  /** The reader's hand outranks a camera move in flight. */
  function stop() {
    if (anim) cancelAnimationFrame(anim);
    anim = null;
  }

  function onwheel(event: WheelEvent) {
    event.preventDefault();
    stop();
    const k = Math.exp(-event.deltaY * 0.0015);
    const next = Math.min(3, Math.max(0.15, scale * k));
    // Zoom about the cursor, not the origin, or the picture slides away.
    const px = (event.offsetX - tx) / scale;
    const py = (event.offsetY - ty) / scale;
    tx = event.offsetX - px * next;
    ty = event.offsetY - py * next;
    scale = next;
    committed = { k: next, x: tx, y: ty, frame: cameraFrame ?? data.bounds };
  }

  let start = { x: 0, y: 0, tx: 0, ty: 0 };
  function ondown(event: PointerEvent) {
    if (event.button !== 0) return;
    stop();
    // The reader's hand takes the camera as it is drawn, so a cancelled
    // glide does not leave the committed camera somewhere else.
    committed = { k: scale, x: tx, y: ty, frame: cameraFrame ?? data.bounds };
    dragging = true;
    start = { x: event.clientX, y: event.clientY, tx, ty };
    (event.currentTarget as Element).setPointerCapture(event.pointerId);
  }
  function onmove(event: PointerEvent) {
    if (!dragging) return;
    tx = start.tx + (event.clientX - start.x);
    ty = start.ty + (event.clientY - start.y);
    committed = { k: scale, x: tx, y: ty, frame: cameraFrame ?? data.bounds };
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
  type P = { x: number; y: number };

  /**
   * Rows, top first, each with its boxes left to right.
   *
   * The router cares about rows for one reason: the band between two rows is
   * the only place on the page that is empty by construction, and a wire that
   * only travels through empty bands cannot cut in front of a card.
   */
  const rows = $derived.by(() => {
    const map = new Map<number, SliceNode[]>();
    for (const n of data.nodes) {
      const k = Math.round(n.y);
      const list = map.get(k) ?? [];
      list.push(n);
      map.set(k, list);
    }
    return [...map.entries()]
      .sort((a, b) => a[0] - b[0])
      .map(([y, boxes]) => ({ y, h: boxes[0].h, boxes: boxes.sort((a, b) => a.x - b.x) }));
  });

  const rowOf = $derived.by(() => {
    const m = new Map<number, number>();
    rows.forEach((r, i) => r.boxes.forEach((b) => m.set(Math.round(b.y), i)));
    return m;
  });

  /** The empty band below a row. */
  const bandBelow = (i: number): { top: number; bottom: number } => {
    const top = i < rows.length ? rows[Math.max(0, i)].y + rows[Math.max(0, i)].h : 0;
    const bottom = i + 1 < rows.length ? rows[i + 1].y : top + 68;
    return { top, bottom };
  };

  /** The empty band a horizontal line at `y` sits in. A wire that climbs
   *  belongs to the band above it, so the row index is the wrong way to ask. */
  const roomAt = (y: number): { top: number; bottom: number } => {
    const below = rows.find((r) => r.y > y);
    const above = [...rows].reverse().find((r) => r.y + r.h <= y);
    return {
      top: above ? above.y + above.h : 0,
      bottom: below ? below.y : y + 68,
    };
  };

  /** How far left and right the picture reaches, which is where a wire may
   *  pass when it has to go around everything. */
  const span = $derived.by(() => {
    const xs = rows.flatMap((r) => r.boxes.flatMap((b) => [b.x, b.x + b.w]));
    return { lo: Math.min(...xs) - 44, hi: Math.max(...xs) + 44 };
  });

  /**
   * The nearest vertical line that misses every box in the rows in between.
   * A detest that wanders outwards from the far end finds the shortest legal
   * one, which is the detour a reader would draw by hand.
   */
  function corridor(x: number, above: number, below: number): number | null {
    const blocked = (at: number) =>
      rows
        .slice(above + 1, below)
        .some((r) => r.boxes.some((b) => at > b.x - 9 && at < b.x + b.w + 9));
    if (!blocked(x)) return x;
    for (let step = 1; step * 14 < span.hi - span.lo; step++) {
      for (const q of [x - step * 14, x + step * 14]) {
        if (q >= span.lo && q <= span.hi && !blocked(q)) return q;
      }
    }
    // Nothing free between the rows. The caller sends the wire round the
    // outside instead, and the frame grows to include it.
    return null;
  }

  /**
   * An arrow goes down, across a band, and down again.
   *
   * A curve that shortcuts across the picture is a line that runs over the
   * cards it passes, and a card with a line through it is unreadable. So a
   * forward arrow leaves the bottom of its box, travels the empty band, and
   * drops into the top of its target. Where several arrows cross the same
   * band they get separate lanes, or they would read as one road.
   *
   * An arrow that goes backwards or sideways has no band to use, so it bows
   * out to the side, where it reads as an aside rather than as a step.
   */
  /** One edge's name. The router keys by it and the drawing looks up by it,
   *  so it is spelled once. */
  const ekey = (e: SliceEdge) => `${e.from}->${e.to}->${e.kind}`;

  type Route = { pts: P[]; gate: P; run: [P, P]; band: number; lane: number; lanes: number };

  /** Where lane `k` of `n` runs inside a band: always inside it, always
   *  evenly spaced, whatever the band's height happens to be. A wire and the
   *  sentence that explains it both use this, so the sentence is never
   *  floating away from its own line. */
  const laneY = (room: { top: number; bottom: number }, k: number, n: number) =>
    room.top + ((room.bottom - room.top) * (k + 0.5)) / n;

  /** Which side of a box a wire arriving at `y` should touch: the nearer one.
   *  Deciding this from the geometry rather than from a row number means a
   *  wire can never be sent across the very card it is pointing at. */
  const nearSide = (y: number, b: SliceNode) => (y < b.y + b.h / 2 ? b.y : b.y + b.h);

  const routes = $derived.by(() => {
    const out = new Map<string, Route>();
    // Side routes take turns on four tracks outside the picture, so four of
    // them do not read as one road.
    let side = 0;
    const byBand = new Map<number, { key: string; a: SliceNode; b: SliceNode }[]>();
    for (const e of data.edges) {
      const a = byId.get(e.from);
      const b = byId.get(e.to);
      if (!a || !b) continue;
      const key = ekey(e);
      const ia = rowOf.get(Math.round(a.y)) ?? 0;
      const ib = rowOf.get(Math.round(b.y)) ?? 0;
      const list = byBand.get(Math.min(ia, ib)) ?? [];
      list.push({ key, a, b });
      byBand.set(Math.min(ia, ib), list);
    }
    for (const [band, list] of byBand) {
      list.sort((x, y) => x.a.x - y.a.x || x.b.x - y.b.x);
      const room = bandBelow(band);
      // A lane carries a sentence, so it is as tall as one line of text plus
      // air. A lane spaced for a hairline would put two conditions on top of
      // each other and make both unreadable.
      const lanes = Math.max(1, list.length);
      list.forEach((item, i) => {
        const { key, a, b } = item;
        const ia = rowOf.get(Math.round(a.y)) ?? band;
        const ib = rowOf.get(Math.round(b.y)) ?? band;
        const sx = a.x + a.w / 2;
        const tx = b.x + b.w / 2;
        const k = i % lanes;
        const lane = laneY(room, k, lanes);
        if (ib === ia) {
          // Same row: one band carries it. The wire leaves the bottom, runs
          // under the row, and comes up into the target's bottom, so the
          // arrowhead points the way the relation reads.
          const pts: P[] = [
            { x: sx, y: a.y + a.h },
            { x: sx, y: lane },
            { x: tx, y: lane },
            { x: tx, y: nearSide(lane, b) },
          ];
          out.set(key, { pts, gate: pts[0], run: [pts[1], pts[2]], band, lane: k, lanes });
          return;
        }
        if (ib === ia + 1) {
          // One row down: leave the bottom, cross the band, come in the top.
          const pts: P[] = [
            { x: sx, y: a.y + a.h },
            { x: sx, y: lane },
            { x: tx, y: lane },
            { x: tx, y: nearSide(lane, b) },
          ];
          out.set(key, { pts, gate: pts[0], run: [pts[1], pts[2]], band, lane: k, lanes });
          return;
        }
        // Anything else — further down, or back up the page — would cut
        // through the rows in between, so it goes round: out through the band
        // it leaves, along a track outside the picture, and back in through
        // the band it arrives in. A wire that goes back up enters the box from
        // below, so its arrowhead still points the way the relation reads.
        // A wire going down leaves through the bottom and the band beneath
        // its own row; a wire going up leaves through the top and the band
        // above it. Leaving the wrong way would send it straight through the
        // row it just left.
        const down = ib > ia;
        const exit = bandBelow(down ? ia : ia - 1);
        const entry = bandBelow(down ? ib - 1 : ib);
        const laneOut = laneY(exit, k, lanes);
        const laneIn = laneY(entry, (k + 1) % lanes, lanes);
        const sy = down ? a.y + a.h : a.y;
        // Through the gap between the rows if there is one: a wire that
        // stays inside the picture is a wire a reader can follow. Round the
        // outside only when every column is taken.
        const gap = corridor(tx, Math.min(ia, ib), Math.max(ia, ib));
        const drop = gap ?? span.hi + 26 + (side++ % 4) * 14;
        const pts: P[] = [
          { x: sx, y: sy },
          { x: sx, y: laneOut },
          { x: drop, y: laneOut },
          { x: drop, y: laneIn },
          { x: tx, y: laneIn },
          { x: tx, y: nearSide(laneIn, b) },
        ];
        // The caption sits on the run into the target, which is the band
        // above the target's row — not the one below it.
        out.set(key, {
          pts,
          gate: pts[0],
          run: [pts[3], pts[4]],
          band: ib - 1,
          lane: (k + 1) % lanes,
          lanes,
        });
      });
    }
    return out;
  });

  function edgePath(from: SliceNode, to: SliceNode, key: string) {
    const route = routes.get(key);
    if (!route) return "";
    return route.pts.map((p, i) => `${i ? "L" : "M"}${p.x},${p.y}`).join(" ");
  }

  /**
   * Where a condition is written, and on which line.
   *
   * A condition has no independent identity: it is a gate on one wire, at one
   * place, for one reason. So it is packed into the band its wire runs
   * through, on that wire's own lane, and it slides along the wire from the
   * middle outwards until it finds room. A caption that cannot be placed is
   * left off: the dashed wire still says a condition exists, and a caption
   * nobody can read is not a caption.
   */
  const whenAt = $derived.by(() => {
    type Pill = {
      x: number;
      y: number;
      text: string;
      story: boolean;
      w: number;
      h: number;
      gate: P;
    };
    const placed = new Map<string, Pill>();

    // The band between two rows is the unit of placement, because that is
    // where a wire's run is and a caption belongs to its wire. Captions in
    // one band take turns: the first lane that has room for it, else the
    // next lane, else it is left off.
    type Spot = { e: SliceEdge; run: [P, P]; gate: P; lane: number; lanes: number; pill: Pill };
    const bands = new Map<number, Spot[]>();
    for (const e of data.edges) {
      if (!captioned(e)) continue;
      const key = ekey(e);
      const route = routes.get(key);
      if (!route) continue;
      const text = e.when ?? "";
      const { w, h } = sizeOf(key, text, e.has_story);
      const list = bands.get(route.band) ?? [];
      list.push({
        e,
        run: route.run,
        gate: route.gate,
        lane: route.lane,
        lanes: route.lanes,
        pill: { x: 0, y: 0, text, story: e.has_story, w, h, gate: route.gate },
      });
      bands.set(route.band, list);
    }

    for (const [band, list] of bands) {
      const room = bandBelow(band);
      // Widest first: when two sentences want the same lane, the one that
      // needs more room is the one that cannot be squeezed elsewhere.
      list.sort((a, b) => b.pill.w - a.pill.w);
      const taken: Pill[] = [];
      for (const { e, pill, run, lane, lanes } of list) {
        const key = ekey(e);
        pill.y = laneY(room, lane, lanes);
        // Along its own wire, from the middle outwards: the sentence stays on
        // the line it explains, and slides towards the bead only as far as it
        // has to.
        const lo = Math.min(run[0].x, run[1].x);
        const hi = Math.max(run[0].x, run[1].x);
        const mid = (lo + hi) / 2;
        // A sentence whose paper hangs off the edge of the picture is a
        // sentence cut in half by the pane. Keep the whole pill inside the
        // drawing, and if the wire has no room for it there, leave it off.
        const lowX = span.lo + pill.w / 2;
        const highX = span.hi - pill.w / 2;
        if (lowX > highX) continue;
        const steps = [0, -12, 12, -24, 24, -36, 36, -48, 48];
        let spot: number | null = null;
        for (const d of steps) {
          // The sentence is wider than most runs, so it is its centre that
          // has to stay on the wire, not its ends.
          const x = Math.min(Math.max(mid + d, Math.max(lo, lowX)), Math.min(hi, highX));
          const clashes = taken.some(
            (o) =>
              Math.abs(o.y - pill.y) < (o.h + pill.h) / 2 + 2 &&
              Math.abs(o.x - x) < (o.w + pill.w) / 2 + 8,
          );
          if (clashes) continue;
          if (data.nodes.some((n) => overBox(x, pill.y, pill.w, pill.h))) continue;
          // Only the middle of the sentence is held off other wires: a line
          // crossing behind the paper edge of a label reads as a label on a
          // diagram, but a sentence sitting *along* a line it does not
          // explain reads as a fact about that line.
          if (wireAt(x, pill.y, Math.min(pill.w, 64), 10, key)) continue;
          spot = x;
          break;
        }
        if (spot === null) continue;
        pill.x = spot;
        taken.push(pill);
      }
      for (const { e, pill } of list) if (taken.includes(pill)) placed.set(ekey(e), pill);
    }
    return placed;
  });

  /**
   * What each arrow does, written on the arrow.
   *
   * A wire with no word is a wire a reader has to guess at: "Web —?→ API"
   * could be a call, a cache, a copy. The verb is already a fact in the
   * file, so the picture says it, at the point where the wire runs through
   * the empty band. Where a condition is also written there, the verb moves
   * towards the departure so the two do not sit on top of each other.
   */
  const kindAt = $derived.by(() => {
    const out = new Map<string, { x: number; y: number; text: string }>();
    const taken: { x: number; y: number; w: number; text: string }[] = [];
    for (const e of data.edges) {
      const key = ekey(e);
      const route = routes.get(key);
      if (!route || !e.kind) continue;
      const [a, b] = route.run;
      const w = e.kind.length * 5.6 + 8;
      const pill = whenAt.get(key);
      // Two wires leaving the same box share an x, so a verb at the middle of
      // each would stack into a column of the same word twice. The lanes of a
      // band take turns along the run instead, so each word sits at its own
      // place on its own line.
      const spread = route.lanes > 1 ? route.lane / (route.lanes - 1) - 0.5 : 0;
      // Strictly across, or it is a wire going up and down: a run with no
      // length at all is a wire that goes straight down, and a word on it
      // belongs beside the line, not on top of it.
      const level = Math.abs(b.x - a.x) > Math.abs(b.y - a.y);
      let spot: { x: number; y: number } | null = null;
      const tries: { x: number; y: number }[] = [];
      if (level) {
        // Along the run: after the sentence when there is one, else spread
        // across the lanes so two parallel wires do not print one word twice.
        const lo = Math.min(a.x, b.x) + w / 2 + 6;
        const hi = Math.max(a.x, b.x) - w / 2 - 6;
        const want = pill ? pill.x + pill.w / 2 + w / 2 + 10 : (a.x + b.x) / 2 + spread * (b.x - a.x) * 0.5;
        for (const d of [0, 14, -14, 28, -28, 42, -42, 56, -56]) {
          tries.push({ x: hi < lo ? want + d : Math.min(Math.max(want + d, lo), hi), y: a.y });
        }
        // A sentence wider than the run leaves no room after it. Then the verb
        // goes on the other side of the sentence, which is still this wire.
        if (pill) tries.push({ x: pill.x - pill.w / 2 - w / 2 - 10, y: a.y });
      } else {
        // Beside the line: a word sitting on a vertical wire reads as a break
        // in the wire. It walks down the line until it is clear of the
        // sentence, the boxes, and the other verbs.
        // Two wires down one column are two lines in the same place, so the
        // words take a side each and the reader follows the word to the line
        // it touches. A word on the same side as its neighbour is a word the
        // reader has to hover to tell apart.
        const mid = laneY(roomAt(a.y), route.lane, route.lanes);
        for (const side of [1, -1]) {
          for (const d of [0, 16, -16, 32, -32, 48, -48, 64, -64]) {
            tries.push({ x: a.x + side * (8 + w / 2), y: mid + d });
          }
        }
      }
      for (const t of tries) {
        // The same word twice within a glance reads as one word repeated, and
        // a reader cannot tell which line it belongs to without hovering. The
        // second one takes the other side of its line instead.
        const twice = taken.some(
          (o) => o.text === e.kind && Math.abs(o.y - t.y) < 64 && Math.abs(o.x - t.x) < 120,
        );
        const clash =
          twice ||
          taken.some((o) => Math.abs(o.y - t.y) < 12 && Math.abs(o.x - t.x) < (o.w + w) / 2 + 8) ||
          [...whenAt.values()].some(
            (p) => Math.abs(p.y - t.y) < (p.h + 12) / 2 && Math.abs(p.x - t.x) < (p.w + w) / 2 + 6,
          );
        if (clash) continue;
        // A verb is two words at most and it carries its own paper, so a
        // line crossing behind it reads as a label on a diagram. A sentence
        // is different: it is long enough to be read along the wrong line.
        if (data.nodes.some((n) => overBox(t.x, t.y, w, 14))) continue;
        spot = t;
        break;
      }
      if (spot === null) continue;
      taken.push({ x: spot.x, y: spot.y, w, text: e.kind });
      out.set(key, { x: spot.x, y: spot.y, text: e.kind });
    }
    return out;
  });

  /**
   * Does any wire but `except` pass through this rectangle?
   *
   * A caption is written on its own wire. Put it on somebody else's and the
   * reader follows the sentence down the wrong line — worse than no caption,
   * because it is confidently wrong. Sampling every 8 units along every
   * segment is cheap and does not care how a route is shaped.
   */
  function wireAt(x: number, y: number, w: number, h: number, except: string): boolean {
    for (const [key, r] of routes) {
      if (key === except) continue;
      for (let i = 1; i < r.pts.length; i++) {
        const a = r.pts[i - 1];
        const b = r.pts[i];
        const steps = Math.max(1, Math.ceil(Math.hypot(b.x - a.x, b.y - a.y) / 8));
        for (let k = 0; k <= steps; k++) {
          const px = a.x + ((b.x - a.x) * k) / steps;
          const py = a.y + ((b.y - a.y) * k) / steps;
          if (Math.abs(px - x) <= w / 2 && Math.abs(py - y) <= h / 2) return true;
        }
      }
    }
    return false;
  }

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
   * A box the flow never reaches. It stays on screen — a map that hides
   * things teaches a reader to distrust it — but it is not part of what
   * happens, and the picture says so before a reader traces an arrow to it.
   */
  const off = (id: string) => byId.get(id)?.distance === null;
  const apart = $derived(data.nodes.filter((n) => n.distance === null).length);
  /**
   * A caption on a box is worse than no caption: it covers the title it is
   * sitting on and points at something the sentence is not about.
   */
  const overBox = (x: number, y: number, w: number, h = 18) =>
    data.nodes.find(
      (n) =>
        x + w / 2 > n.x && x - w / 2 < n.x + n.w && y + h / 2 > n.y && y - h / 2 < n.y + n.h,
    );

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
  bind:this={canvasEl}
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
  {#if lensed}
    <p class="legend" bind:clientHeight={legend}>
      Pale boxes belong to another story. Click one to read it, or pick a different story in the
      header.
    </p>
  {:else if conditions > 0}
    <p class="legend" bind:clientHeight={legend}>
      Follow the arrows down, and read the pill on a line before you follow it: that is the
      condition for going that way.
    </p>
  {:else}
    <p class="legend" bind:clientHeight={legend}>
      {#if data.direction === "bottom_up"}
        Read the arrows backwards: <strong>{originTitle || "the work"}</strong> is the work itself,
        and each row above is what leads to it.
      {:else}
        Follow the arrows down: <strong>{originTitle || "the surface"}</strong> is where the story
        starts, and each row is the next thing that happens.
      {/if}
      {#if apart > 0}
        The boxes apart are not in this flow.
      {/if}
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
      <!-- Wires first, under the boxes. An arrow that runs over a card is a
           line through a word, and the card is the thing being read: so the
           drawing puts every wire behind every box, and the router keeps the
           wires in the empty bands between rows anyway. Every relation gets
           one, because an arrow is the only thing a reader can follow. -->
      {#each data.edges as e (ekey(e))}
        {@const from = byId.get(e.from)}
        {@const to = byId.get(e.to)}
        {#if from && to}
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
            <path class="edge-hit" d={edgePath(from, to, ekey(e))} />
            <path
              class="edge"
              class:dim={hot !== null && !isHot}
              class:off={off(e.from) || off(e.to)}
              class:outside={outside(e.from) || outside(e.to)}
              class:hot={isHot}
              class:conditional={Boolean(e.when)}
              d={edgePath(from, to, ekey(e))}
              marker-end={isHot ? "url(#arrow-hot)" : "url(#arrow)"}
            />
            <!-- The word on the wire is the mark that says there is prose
                 behind it: darker ink when the arrow has a story. A dot would
                 be a second mark meaning the same thing, and a page of dots
                 is a page of confetti. -->
            {#if kindAt.get(ekey(e))}
              {@const k = kindAt.get(ekey(e))!}
              <text
                class="kind"
                class:hot={isHot}
                class:story={e.has_story}
                x={k.x}
                y={k.y + 4}>{k.text}</text
              >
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

      <!-- Boxes last of the two, so they are never cut by a wire. -->
      {#each order as n (n.id)}
        {@const expandable = isDoor(n)}
          {@const lonely = !linked.has(n.id)}
          <g
            class="node"
            class:dim={(hot !== null && !hot.has(n.id)) || (match !== null && !match.has(n.id))}
            class:off={off(n.id)}
            class:outside={outside(n.id)}
            class:selected={selected === n.id}
            class:lonely
            style:--dom={n.depth > 1 ? `hsl(${domainHue(n.id)} 34% 44%)` : "var(--line)"}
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
            <!-- What the part does, in its author's words. A box that says
                 only its own name makes the reader open it to find out what
                 it is for, which is the cost this view exists to remove. -->
            {#if n.summary && scale > 0.72}
              <foreignObject x={n.x + 11} y={n.y + 24} width={n.w - 22} height={30} class="gist">
                <div class="gist-text">{n.summary}</div>
              </foreignObject>
            {/if}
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

      <!-- Conditions last, in their own pass: they are captions on top of
           the drawing, and a box painted over one is a caption you cannot
           read. -->
      {#each data.edges as e (ekey(e))}
        {@const when = whenAt.get(`${e.from}->${e.to}->${e.kind}`)}
        {#if when}
          {@const isHot = hot !== null && hot.has(e.from) && hot.has(e.to) &&
            (e.from === hovered || e.to === hovered || e.from === selected || e.to === selected)}
          <g
            class="when-pill"
            data-key={ekey(e)}
            data-lane={routes.get(ekey(e))?.band + ":" + routes.get(ekey(e))?.lane + "/" + routes.get(ekey(e))?.lanes}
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
            <!-- The gate: a bead where the wire leaves the box it came
                 from. The sentence sits further along that same wire, so the
                 wire itself is the thread — a line drawn from the sentence to
                 the bead would only be a second, crooked copy of it. Drawn
                 before the pill so the pill's paper never cuts the bead in
                 half. -->
            {#if when.gate}
              <circle
                class="gate"
                cx={when.gate.x - when.x}
                cy={when.gate.y - when.y}
                r="3.2"
              />
            {/if}
            <!-- HTML inside the SVG, because the browser already knows how
                 to cut a line at a word with an ellipsis and a hand-written
                 character budget would be a second, worse answer. -->
            <foreignObject x={-PILL_MAX / 2} y={-PILL_ROOM / 2} width={PILL_MAX} height={PILL_ROOM}>
              <!-- The sentence is on the pill, so a tooltip that repeats it
                   is a second copy of the same words arriving late. It is
                   worth one only when the pill had to clip them. -->
              <div xmlns="http://www.w3.org/1999/xhtml" class="pill-wrap">
                <div class="pill" title={when.w >= PILL_MAX - 0.5 ? when.text : undefined}>
                  {when.text}
                </div>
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
  /* An arrow with a condition is not the same claim as a plain one, and the
     pill that explains it needs a partner: a caption beside a bundle of
     identical grey lines is a caption about nothing. The dash says "this one
     branches"; the darker ink says "this one is the subject". Both are the
     pill's, and the pill wears the same darker border, so one glance pairs
     them without a legend. */
  .edge.conditional {
    stroke-dasharray: 4 3;
    stroke: color-mix(in srgb, var(--ink-soft) 55%, var(--edge));
    stroke-width: 1.5;
    opacity: 0.9;
  }
  .edge.conditional.hot {
    stroke: var(--edge-hot);
    opacity: 1;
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

  /* The pill is HTML, so its box is CSS: the browser wraps the sentence and
     says how big it came out, and the layout reads that back. */
  .pill-wrap {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 100%;
    height: 100%;
  }
  .when-pill {
    cursor: default;
  }
  .when-pill.story {
    cursor: pointer;
  }
  .when-pill .pill {
    box-sizing: border-box;
    display: block;
    width: fit-content;
    max-width: 236px;
    padding: 2px 8px;
    font: 500 11px/15px var(--sans);
    text-align: center;
    color: var(--ink-2, var(--fg));
    background: var(--paper);
    border: 1px solid color-mix(in srgb, var(--ink-soft) 32%, var(--line));
    /* One line wants a lozenge; two lines want a card with corners a
       reader can see the end of. */
    border-radius: 9px;
    /* Wrapping, never truncating: the words are the point. */
    white-space: normal;
    overflow-wrap: anywhere;
  }
  /* A bead on the wire, in the wire's own ink, ringed with paper so the
     dash does not run through it. This is the point on the arrow where the
     condition applies; the sentence is what it says. */
  .when-pill .gate {
    fill: color-mix(in srgb, var(--ink-soft) 55%, var(--edge));
    stroke: var(--paper);
    stroke-width: 2;
  }
  /* Two conventions, one shape, two places. A condition on containment is
     written on the box's own edge and wears the box's colours, because it is
     part of the frame: this box is here because of that. A condition on a
     wire is written on the wire and wears the wire's ink, because it is part
     of the line: this arrow happens when. A reader never has to ask which
     kind of sentence they are looking at. */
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

  /* The verb on a wire. Small, quiet, and haloed with paper so a crossing
     line does not run through the word that explains the line. */
  /* The verb is not part of the picture until the reader asks about a line.
     Twelve verbs on twelve wires is a page of words competing with the boxes,
     and a reader who wants the shape does not need them. Hovering the wire —
     or either box it joins — puts its verb on the line, in place, where it
     was measured to sit. Nothing moves, because the room was kept for it. */
  .kind {
    font: 500 9.5px var(--sans);
    letter-spacing: 0.04em;
    fill: var(--ink-soft);
    text-anchor: middle;
    stroke: var(--paper);
    stroke-width: 3px;
    paint-order: stroke;
    pointer-events: none;
    opacity: 0;
    transition: opacity 110ms;
  }
  .edge-group:hover .kind,
  .kind.hot {
    opacity: 1;
    fill: var(--ink);
  }
  /* Darker ink means there is prose behind the word: the reader can open the
     arrow. The wire itself is the click target, so the word stays inert. */
  .kind.story {
    fill: var(--ink);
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
     neighbour at all: the arrows around it are dimmed with it. Still legible,
     because "not on this path" is a fact about the path, not a reason to hide
     a third of the system from someone reading the whole of it. */
  .node.off,
  .edge.off {
    opacity: 0.45;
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
  /* A box nothing points at, and which points at nothing, is not a step. It
     stays on the page because a map that hides things teaches a reader to
     distrust it, but it is drawn as a suggestion. */
  .lonely .box {
    stroke-dasharray: 3 3;
    fill: var(--paper-raised);
  }
  .lonely .label {
    fill: var(--muted);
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
  /* What the part does. Wrapped and clamped by the browser, because SVG text
     has no `text-overflow` and a guessed character count is a count that
     spills the moment the type changes. */
  .gist {
    pointer-events: none;
    overflow: hidden;
  }
  .gist-text {
    font: 10px/1.3 var(--sans);
    color: var(--muted);
    display: -webkit-box;
    -webkit-line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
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
