<script lang="ts">
  import * as api from "./lib/bridge";
  import type { LevelRow, NodeDetail, Slice, WorkspaceInfo } from "./lib/bridge";
  import Flow from "./lib/views/Flow.svelte";
  import Outline from "./lib/views/Outline.svelte";
  import Matrix from "./lib/views/Matrix.svelte";
  import Story from "./lib/panes/Story.svelte";
  import Source from "./lib/panes/Source.svelte";
  import { Buffer } from "./lib/editor/buffer";
  import FilterBar from "./lib/views/FilterBar.svelte";
  import { pickFolder, folderName } from "./lib/picker";
  import * as nav from "./lib/nav";
  import Cli from "./lib/panes/Cli.svelte";
  import Edge from "./lib/panes/Edge.svelte";
  import Session from "./lib/panes/Session.svelte";
  import SessionPicker from "./lib/panes/SessionPicker.svelte";
  import FeaturePicker from "./lib/panes/FeaturePicker.svelte";
  import Feature from "./lib/panes/Feature.svelte";
  import Walkthrough from "./lib/panes/Walkthrough.svelte";
  import type { EdgeDetail, FeatureDetail, LiveEvent, SessionInfo } from "./lib/bridge";

  type View = "flow" | "dsm" | "outline";
  type Pane = "story" | "code" | "session" | "walkthrough";

  let info = $state<WorkspaceInfo | null>(null);
  let rows = $state<LevelRow[]>([]);
  let data = $state<Slice | null>(null);
  let detail = $state<NodeDetail | null>(null);
  let file = $state<Buffer | null>(null);
  /** The anchor the reader clicked in a story, which outranks the node's own. */
  let opened = $state<{ path: string; symbol: string | null; line?: number | null } | null>(null);
  let error = $state<string | null>(null);

  let view = $state<View>("flow");
  /** Width of the reading pane. Remembered, because a reader's preference
   *  about how much code they want to see does not change between visits. */
  let paneWidth = $state(800);
  /** True while the splitter is held, so the whole window can stop
   *  selecting text: a drag that highlights half the map is not a resize. */
  let dragging = $state(false);
  let pane = $state<Pane>("story");
  let level = $state(1);
  let scope = $state<string | null>(null);
  let selected = $state<string | null>(null);
  /** The connection being read, when the subject is an arrow. */
  let edge = $state<EdgeDetail | null>(null);
  let edgeKey = $state<string | null>(null);
  /** Every session in the bundle; the active one gets a chip in the header. */
  let sessions = $state<SessionInfo[]>([]);
  let openSession = $state<string | null>(null);
  /**
   * Where the story starts, when the reader asked for a place. The bundle
   * decides this on its own — its walk names both ends — so this is only
   * ever set by a link, which is what makes "start here" shareable.
   */
  let from = $state<string | null>(null);
  /** Which end of the flow the reader asked for, or null for the bundle's own
   *  answer. Never a switch in the chrome: a flow view that was written
   *  inward opens inward, and a link may ask for either. */
  let direction = $state<"top_down" | "bottom_up" | null>(null);
  /** The story being read, when the reader picked one. Null means the first,
   *  which is the reading a bundle opens on. */
  let feature = $state<string | null>(null);
  let featureDetail = $state<FeatureDetail | null>(null);
  let featureRequest = 0;
  /** True for a moment after live events landed, so the map can say it moved. */
  let touched = $state(false);

  /** The pane can be wide, but never wider than the window can pay for. */
  function setPaneWidth(next: number) {
    const ceiling = Math.max(320, Math.round(window.innerWidth - 420));
    paneWidth = Math.min(ceiling, Math.max(300, Math.round(next)));
    try {
      localStorage.setItem("sight.paneWidth", String(paneWidth));
    } catch {
      // A blocked storage API is not a reason to lose the drag.
    }
  }

  function startDrag(e: PointerEvent) {
    e.preventDefault();
    dragging = true;
    const startX = e.clientX;
    const startWidth = paneWidth;
    const move = (ev: PointerEvent) => setPaneWidth(startWidth - (ev.clientX - startX));
    const stop = () => {
      dragging = false;
      window.removeEventListener("pointermove", move);
      window.removeEventListener("pointerup", stop);
    };
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", stop);
  }

  /** The feature being read, or null for the whole system. A reading is
   *  something a reader chooses, so a bundle opens on the map and not on the
   *  first story in the folder. */
  const current = $derived(info?.features.find((f) => f.id === feature) ?? null);
  const hasWalkthrough = $derived(
    current?.views.some((view) => view.layer === "narrative" && view.type === "walkthrough") ??
      false,
  );

  const activeSession = $derived(sessions.find((s) => s.status === "active") ?? null);
  const session = $derived(sessions.find((s) => s.id === openSession) ?? null);

  /** Everything the address bar says, as one value. */
  const subject = $derived<nav.Subject>({
    level,
    scope,
    node: selected,
    view,
    pane,
    edge: edgeKey,
    session: openSession,
    from,
    direction,
    feature,
  });
  /** Node ids the filter bar matched, or null when nothing is filtered. */
  let match = $state<Set<string> | null>(null);
  /** The folder this window is looking at, when it opened one itself. */
  let bundle = $state<string | null>(null);
  /** Set when the app has no bundle at all, so the first screen is a door. */
  let needsBundle = $state(false);

  const titles = $derived(new Map(data?.nodes.map((n) => [n.id, n.title]) ?? []));

  async function boot() {
    try {
      const saved = Number(localStorage.getItem("sight.paneWidth"));
      if (saved) setPaneWidth(saved);
      if (api.inTauri) bundle = await api.currentBundle();
      // The URL is the subject. A second window opens with `?node=…`, and
      // a screenshot can ask for the same thing a click would.
      const start = nav.fromQuery(location.search);
      level = start.level;
      scope = start.scope;
      view = start.view;
      pane = start.pane;
      from = start.from;
      direction = start.direction;
      feature = start.feature;

      const workspace = await api.workspace();
      if (start.feature && !location.search.includes("pane=")) {
        const requested = workspace.features.find((item) => item.id === start.feature);
        // A feature URL names the reading, not a hidden tab. Its declared
        // walkthrough is the default narrative; prose remains the fallback.
        const walkthrough = requested?.views.some(
          (view) => view.layer === "narrative" && view.type === "walkthrough",
        );
        start.pane = walkthrough ? "walkthrough" : "story";
        pane = start.pane;
        // Opening a feature with a walkthrough starts at its first step, so
        // the first map fitted is the feature's own level rather than the
        // whole system one level up. Otherwise the map is fitted twice on
        // the way in and the first card lands wherever the second fit leaves
        // it.
        if (walkthrough && !start.node) {
          const detail = await api.feature(start.feature).catch(() => null);
          const first = detail?.walkthrough?.[0]?.node.id;
          if (first) start.node = first;
        }
      }
      rows = await api.levels();
      sessions = await api.sessions().catch(() => []);
      // The address bar wins: a link to a session opens that session.
      openSession =
        (start.session && sessions.some((s) => s.id === start.session) ? start.session : null) ??
        sessions.find((s) => s.status === "active")?.id ??
        sessions[sessions.length - 1]?.id ??
        null;
      // Apply the start before the first read: a link to a node raises the
      // level to where the node is drawn, and one read at that level is the
      // whole of what the window needs. `info` is set last so the slice
      // effect does not fetch the level above on the way in.
      if (start.node) await apply(start, false);
      info = workspace;
      await reload();

      if (start.edge) {
        // The subject is derived from `edgeKey`, so opening an arrow from a
        // URL has to set both, or the next move in the app would forget it.
        edgeKey = start.edge;
        await readEdge(start.edge, false);
      }
    } catch (e) {
      // A folder with no bundle is not a failure, it is the first screen.
      // The desktop app can open another folder from here; a browser tab
      // is bound to whatever `sight serve` was started on.
      const message = String(e);
      if (/no bundle|no workspace\.toml|cannot read/i.test(message)) {
        needsBundle = true;
        bundle = null;
      } else {
        error = message;
      }
    }
  }

  async function openFolder() {
    const picked = await pickFolder("Open a repository or a .sight folder");
    if (!picked) return;
    await loadBundle(() => api.openBundle(picked));
  }

  async function createBundle() {
    const picked = await pickFolder("Choose a folder to describe");
    if (!picked) return;
    await loadBundle(() => api.initBundle(picked));
  }

  /** Every way in goes through here, so the reset is written once. */
  async function loadBundle(open: () => Promise<WorkspaceInfo>) {
    error = null;
    try {
      info = await open();
      needsBundle = false;
      bundle = info.repo;
      level = 1;
      scope = null;
      selected = null;
      match = null;
      detail = null;
      file = null;
      rows = await api.levels();
      await reload();
    } catch (e) {
      error = String(e);
    }
  }

  /**
   * Every move goes through here.
   *
   * The address bar is the subject, so writing it *is* recording history;
   * there is no second stack to keep in step. `push` is true for a place
   * you travelled to and false for a change of pane, which is a detail of
   * the view rather than a place.
   */
  async function apply(next: nav.Subject, push = true) {
    // A node has to be on the page to be read, so asking for one raises
    // the level to where it is drawn rather than selecting an absence.
    // A start does not: the slice promotes it to the box that contains it,
    // so a story that starts at a module still starts somewhere visible at
    // the domain level instead of dragging the reader into the modules.
    const depth = next.node ? next.node.split(".").length : 0;
    next = { ...next, level: Math.max(next.level, depth) };
    level = next.level;
    scope = next.scope;
    view = next.view;
    pane = next.pane;
    from = next.from;
    direction = next.direction;
    feature = next.feature;
    // Going back to a session link has to land on that session, and
    // leaving the pane does not forget which one you were reading.
    if (next.session && next.session !== openSession) openSession = next.session;
    if (next.edge !== edgeKey) {
      edgeKey = next.edge;
      if (next.edge) await readEdge(next.edge, false);
      else edge = null;
    }
    if (next.node !== selected) {
      selected = next.node;
      opened = null;
      await read(next.node);
    }
    nav.write(next, push);
  }

  /** Fetch the story for a node, or forget it when there is none. */
  async function read(id: string | null) {
    if (!id) {
      detail = null;
      return;
    }
    try {
      detail = await api.node(id);
    } catch (e) {
      error = String(e);
    }
  }

  /** The browser's own back and forward, restored into the app's state. */
  async function restore() {
    await apply(nav.fromQuery(location.search), false);
  }

  async function reload() {
    data = await api.slice({ level, feature: current?.id, scope, from, direction });
  }

  /** The feature's own prose, which is what the pane says when nothing is
   *  selected: the story of the change, then the beats that walk through it. */
  async function readFeature(id: string | null) {
    const request = ++featureRequest;
    if (!id) {
      featureDetail = null;
      return;
    }
    if (featureDetail?.id !== id) featureDetail = null;
    try {
      const next = await api.feature(id);
      if (request === featureRequest) featureDetail = next;
    } catch (e) {
      if (request === featureRequest) error = String(e);
    }
  }

  /** Flipping to another reading. A feature is a place, so the address bar
   *  records it and the back button returns to the one before. Picking the
   *  one you are already in goes back to the top of it. */
  async function pickFeature(id: string | null) {
    // The feature loader and the first-step effect own the rest. Keeping the
    // request in one place prevents a slow previous feature from winning.
    const next = info?.features.find((item) => item.id === id);
    const walkthrough = next?.views.some(
      (view) => view.layer === "narrative" && view.type === "walkthrough",
    );
    await apply(
      { ...subject, feature: id, node: null, edge: null, pane: walkthrough ? "walkthrough" : "story" },
      true,
    );
  }

  /** An agent can name the reading it wants without finding the tab. */
  async function openWalkthrough(id: string) {
    try {
      // The event may arrive just after the feature was created. Read the
      // declaration from disk instead of waiting for the next workspace poll.
      const detail = await api.feature(id);
      const declared = detail.views.some(
        (view) => view.layer === "narrative" && view.type === "walkthrough",
      );
      if (!declared) return;
      if (!info?.features.some((item) => item.id === id)) {
        info = await api.workspace();
      }
      await apply(
        { ...subject, feature: id, node: null, edge: null, pane: "walkthrough" },
        true,
      );
    } catch {
      // A notification for a feature that is not in this bundle is not a
      // reason to replace the reader's current place.
    }
  }

  /** A step is a place in the feature, not a new navigation stack. */
  async function walkthroughAt(id: string) {
    await apply({ ...subject, node: id, edge: null, pane: "walkthrough" }, true);
  }

  $effect(() => {
    void level;
    void scope;
    void from;
    void direction;
    void current;
    if (info) reload().catch((e) => (error = String(e)));
  });

  $effect(() => {
    void current;
    if (info) readFeature(current?.id ?? null);
  });

  $effect(() => {
    // A change of pane is not a journey, so it replaces the entry rather
    // than adding one. Everything else was already written by `apply`.
    void pane;
    void view;
  });

  $effect(() => {
    // A shared link can name a feature without naming its first stop. Select
    // that stop without adding a history entry, so the map and the reading
    // pane never disagree about where the walkthrough begins.
    if (pane !== "walkthrough" || !hasWalkthrough || !current || !featureDetail || featureDetail.id !== current.id || selected) return;
    const first = featureDetail.walkthrough[0]?.node.id;
    if (first) void apply({ ...subject, node: first, pane: "walkthrough" }, false);
  });

  /**
   * An edge is `from|to|kind`, and it is asked for on click rather than
   * carried on every slice: a slice is drawn once, an edge is read once.
   */
  async function readEdge(key: string, push = true) {
    const [from, to, kind] = key.split("|");
    try {
      edge = await api.edge(from, to, kind);
    } catch (e) {
      error = String(e);
      return;
    }
    selected = null;
    detail = null;
    pane = "story";
    if (push) await apply({ ...subject, edge: key, node: null, pane: "story" });
  }

  function selectEdge(from: string, to: string, kind: string) {
    void readEdge(`${from}|${to}|${kind}`);
  }

  async function select(id: string) {
    opened = null;
    await apply({ ...subject, node: id, edge: null, pane: "story" });
  }

  function walkthroughConnection(from: string, to: string, kind: string) {
    void readEdge(`${from}|${to}|${kind}`);
  }

  async function drill(id: string) {
    // Opening a domain clears the selection: the node you were reading is
    // not inside the thing you just opened, so keeping it would leave the
    // trail pointing at a place you are no longer looking at.
    await apply({
      ...subject,
      scope: id,
      level: id.split(".").length + 1,
      node: null,
      edge: null,
    });
  }

  /**
   * What the code tab is looking at, which is a function of the selection
   * rather than a leftover from the last file anyone opened.
   *
   * A node has anchors; the first is its home. Clicking an anchor inside a
   * story overrides that for as long as the node stays selected, so a
   * second anchor opens without the first one being lost.
   *
   * An edge has anchors too, and for the same reason: the code that decides
   * a branch is a place, and the Code tab should already be there when a
   * reader clicks the condition that names it.
   */
  const codeTarget = $derived(opened ?? detail?.anchors?.[0] ?? edge?.anchors?.[0] ?? null);

  async function loadFile(path: string, symbol: string | null, line: number | null) {
    file = await Buffer.open(path, symbol, line);
  }

  // The code tab follows the selection, including while it is not the tab
  // on screen: clicking Loader and then Code has to show Loader.
  $effect(() => {
    const target = codeTarget;
    if (!target) {
      if (!file) return;
      file = null;
      return;
    }
    if (file && file.path === target.path && file.symbol === target.symbol) return;
    void loadFile(target.path, target.symbol ?? null, target.line ?? null);
  });

  /** Another session is another place, so it is a navigation. */
  async function openSessionAt(id: string) {
    openSession = id;
    await apply({ ...subject, pane: "session", session: id }, true);
  }

  async function open(path: string, symbol: string | null, line: number | null = null) {
    opened = { path, symbol, line };
    await apply({ ...subject, pane: "code" }, false);
  }

  async function goLevel(next: number) {
    // A scope deeper than the level no longer makes sense.
    const keep = scope && scope.split(".").length < next ? scope : null;
    await apply({ ...subject, level: next, scope: keep, node: keep ? selected : null });
  }

  async function up() {
    const parent = nav.parentOf(scope, selected);
    await apply({
      ...subject,
      scope: parent,
      node: null,
      level: parent ? parent.split(".").length + 1 : 1,
    });
  }

  /** A crumb is a place: the root is the whole system, an id is a domain. */
  async function goCrumb(crumb: nav.Crumb) {
    if (!crumb.id) {
      await apply({ ...nav.HOME, view, pane: "story" });
      return;
    }
    const depth = crumb.id.split(".").length;
    if (depth >= level) await apply({ ...subject, scope: crumb.id, node: null });
    else await apply({ ...subject, scope: crumb.id, node: null, level: depth + 1 });
  }

  async function navigate(id: string) {
    // A link to a node that is not in the current slice still has to work,
    // so jump the level to where the node lives.
    const depth = id.split(".").length;
    await apply({ ...subject, node: id, level: Math.max(level, depth), pane: "story" });
  }

  const crumbs = $derived.by(() => {
    const trail = nav.trail(scope, selected, titles);
    if (!edge) return trail;
    // An arrow is a place too, so it gets the last crumb rather than
    // leaving the trail pointing at whatever box was selected before.
    return [
      ...trail.map((c) => ({ ...c, here: false })),
      { id: null, label: `${edge.from_title} → ${edge.to_title}`, here: true },
    ];
  });

  function onKey(e: KeyboardEvent) {
    const typing = (e.target as HTMLElement)?.closest("input, textarea, [contenteditable]");
    if (typing) return;
    if (e.metaKey && e.key === "[") {
      e.preventDefault();
      history.back();
    } else if (e.metaKey && e.key === "]") {
      e.preventDefault();
      history.forward();
    } else if (e.key === "Escape") {
      e.preventDefault();
      up();
    }
  }

  addEventListener("popstate", restore);

  /**
   * Everything on screen, read again.
   *
   * This is the whole of what a live event does. It is deliberately the same
   * calls a click makes, because an event is a reason to look, not a second
   * way to know: if the file did not actually change, this re-reads the same
   * bytes and nothing moves.
   */
  async function refresh() {
    if (!info) return;
    try {
      info = await api.workspace();
      rows = await api.levels();
      await reload();
      if (selected) await read(selected);
      if (edgeKey) await readEdge(edgeKey, false);
      if (current) await readFeature(current.id);
    } catch (e) {
      error = String(e);
    }
  }

  /**
   * A burst becomes one read.
   *
   * An agent writes a node, its story, and an anchor in three files within a
   * few milliseconds; three reads of the same workspace would be three times
   * the work for one picture. The timer is not a poll — it never fires on its
   * own, it only waits for a burst to finish arriving.
   */
  let pending: ReturnType<typeof setTimeout> | null = null;
  let running = false;
  async function settle(flash = true) {
    pending = null;
    if (running) {
      pending = setTimeout(() => settle(flash), 120);
      return;
    }
    running = true;
    try {
      await refresh();
    } finally {
      running = false;
    }
    if (!flash) return;
    touched = true;
    setTimeout(() => (touched = false), 900);
  }

  /**
   * Ask for a read soon, and do not ask twice.
   *
   * A burst of writes is one read. This is not a poll: the timer never fires
   * on its own, it only waits for the burst to finish arriving.
   */
  function soon(flash = true) {
    if (pending) clearTimeout(pending);
    pending = setTimeout(() => settle(flash), 140);
  }

  /**
   * An event may name a place — but only move the reader who has none,
   * except for an explicit walkthrough request from the agent.
   *
   * When an agent opens the window and starts working, the first feature
   * event pulls the reader into that feature and the events after it draw
   * live inside. Once the reader has picked a box or a reading, ordinary
   * events stop steering: the hand outranks the agent. A walkthrough update
   * is different because the agent explicitly asked for that reading.
   */
  function follow(event: LiveEvent) {
    if (!event.subject.startsWith("feature:")) return;
    const id = event.subject.slice("feature:".length);
    if (!id) return;
    if (event.type === "walkthrough.updated") {
      void openWalkthrough(id);
      return;
    }
    if (feature || selected || edgeKey) return;
    if (id === current?.id) return;
    void pickFeature(id);
  }

  let stopLive: (() => void) | null = null;
  api.onLive((event) => {
    follow(event);
    soon();
  }).then((stop) => (stopLive = stop));

  // The socket belongs to the window, so it closes with it.
  $effect(() => () => stopLive?.());

  /**
   * Coming back to the window is a reason to look.
   *
   * A line can be missed — a socket that was not yet bound, a burst that
   * arrived while the webview was busy — and a reader who returns to a stale
   * picture has no way to tell it is stale. Focus is the honest moment to
   * read again: the human is here, and nothing is on a timer.
   */
  $effect(() => {
    const look = () => soon(false);
    window.addEventListener("focus", look);
    return () => window.removeEventListener("focus", look);
  });

  boot();
</script>

<div class="app" class:dragging onkeydown={onKey} role="presentation">
  <header>
    <div class="brand">
      <span class="mark">◑</span>
      <span class="name">{info?.name ?? "Sight"}</span>
    </div>

    {#if bundle}
      <button class="folder" onclick={openFolder} title={bundle}>
        {folderName(bundle)}
        <span class="swap">change</span>
      </button>
    {/if}

    {#if data}
      <nav class="levels">
      {#each rows as row (row.level)}
        <button class="pill" data-on={row.level === level} onclick={() => goLevel(row.level)}>
          L{row.level}
          <span class="n">{row.nodes}</span>
        </button>
      {/each}
      </nav>
    {/if}

    {#if data}
    <div class="history">
      <button class="arrow" title="Back (⌘[)" onclick={() => history.back()}>‹</button>
      <button class="arrow" title="Forward (⌘])" onclick={() => history.forward()}>›</button>
      <button class="arrow up" title="Up one level (Esc)" onclick={up} disabled={!scope && !selected}>
        ↑
      </button>
    </div>

    <nav class="crumbs" aria-label="Breadcrumb">
      <!-- The root and an arrow both have no id, so the key falls back to
           the position: two crumbs that are both "here" are still two
           different places, and a duplicate key throws. -->
      {#each crumbs as crumb, i (crumb.id ?? `here-${i}`)}
        {#if i > 0}<span class="sep">›</span>{/if}
        {#if crumb.here}
          <span class="crumb here" aria-current="page">{crumb.label}</span>
        {:else}
          <button class="crumb" onclick={() => goCrumb(crumb)}>{crumb.label}</button>
        {/if}
      {/each}
    </nav>
    {/if}

    <div class="right">
      {#if activeSession}
        <button
          class="session-chip"
          title="The session in progress — {activeSession.id}"
          onclick={() => {
            openSession = activeSession.id;
            apply({ ...subject, pane: "session" }, false);
          }}
        >
          <span class="dot"></span>
          {activeSession.title}
        </button>
      {/if}
      {#if info && info.features.length > 0}
        <FeaturePicker
          features={info.features}
          current={current?.id ?? null}
          onpick={pickFeature}
        />
      {/if}
      {#if info && info.errors > 0}
        <span class="bad">{info.errors} errors</span>
      {/if}
      <div class="tabs">
        <button data-on={view === "flow"} onclick={() => apply({ ...subject, view: "flow" }, false)}>
          flow
        </button>
        <button data-on={view === "dsm"} onclick={() => apply({ ...subject, view: "dsm" }, false)}>
          dsm
        </button>
        <button
          data-on={view === "outline"}
          onclick={() => apply({ ...subject, view: "outline" }, false)}
        >
          outline
        </button>
      </div>
    </div>
  </header>

  {#if error}
    <div class="error">
      <strong>Cannot read the bundle.</strong>
      <pre>{error}</pre>
      <p>Is <code>sight serve</code> running, or is this the desktop app?</p>
    </div>
  {:else if needsBundle}
    <div class="welcome">
      <h1>Sight reads a folder that describes itself.</h1>
      <p>
        A repository with a <code>.sight</code> bundle opens as a map you can read at three sizes:
        the whole system, the narrative of one part, the code underneath. Sight reads the bundle and
        never writes to it — the map is written by an agent, or by you.
      </p>
      {#if api.inTauri}
        <div class="doors">
          <button class="door" onclick={openFolder}>
            <strong>Open a repository</strong>
            <span>Point at a folder that already has a <code>.sight</code> bundle.</span>
          </button>
          <button class="door" onclick={createBundle}>
            <strong>Start a new bundle</strong>
            <span>Writes the smallest <code>.sight/workspace.toml</code> that can be opened.</span>
          </button>
        </div>
      {:else}
        <p class="hint">
          This window is a browser tab, so it can only read the folder
          <code>sight serve</code> was started on. Run <code>sight serve &lt;path&gt;</code> on a
          repository that has a bundle, or open the desktop app to pick one.
        </p>
      {/if}
      <Cli />

      <p class="foot">
        In a terminal: <code>sight init &lt;path&gt;</code>, then <code>sight check &lt;path&gt;</code>.
      </p>
    </div>
  {:else if !data}
    <div class="loading">Reading the bundle…</div>
  {:else if data.nodes.length === 0}
    <div class="welcome">
      <h1>This bundle has no nodes yet.</h1>
      <p>
        <code>{info?.root}</code> opened cleanly, but nothing is mapped. A bundle is written by an
        agent — one folder per subject, one concern per file — and <code>sight check</code> is what
        tells you whether it holds together.
      </p>
      <pre class="spec">nodes/&lt;domain&gt;/node.toml        id, kind, title, anchors
nodes/&lt;domain&gt;/story.md         why it exists, no headings
nodes/&lt;domain&gt;/map.toml         edges between its children</pre>
      <p class="foot">
        The format is in <code>docs/agent-spec.md</code>; <code>sight check</code> reports every
        rule it breaks.
      </p>
    </div>
  {:else}
    <main>
      <section class="left">
        <FilterBar {data} {match} onchange={(next) => (match = next)} />
        <div class="canvas" class:touched>
          {#if view === "flow"}
            <Flow {data} {selected} {match} onselect={select} ondrill={drill} onedge={selectEdge} />
          {:else if view === "dsm"}
            <Matrix {data} {selected} {match} onselect={select} ondrill={drill} />
          {:else}
            <Outline {data} {selected} {match} onselect={select} ondrill={drill} />
          {/if}
        </div>
      </section>

      <!-- A drag handle, because the pane is a reader's instrument: the
           story is narrow and the code is wide, and which one you want
           changes with what you are doing. Double-click resets. -->
      <div
        class="splitter"
        role="separator"
        aria-orientation="vertical"
        aria-label="Resize the reading pane"
        aria-valuenow={Math.round(paneWidth)}
        tabindex="0"
        onpointerdown={startDrag}
        ondblclick={() => setPaneWidth(800)}
        onkeydown={(e) => {
          if (e.key === "ArrowLeft") setPaneWidth(paneWidth + 40);
          else if (e.key === "ArrowRight") setPaneWidth(paneWidth - 40);
        }}
      ></div>

      <aside style="width: {paneWidth}px">
        <div class="ptabs">
          {#if session}
            <button
              data-on={pane === "session"}
              onclick={() => apply({ ...subject, pane: "session" }, false)}
            >
              session
            </button>
          {/if}
          {#if hasWalkthrough && featureDetail?.walkthrough.length}
            <button
              data-on={pane === "walkthrough"}
              onclick={() => apply({ ...subject, pane: "walkthrough" }, false)}
            >
              walkthrough
            </button>
          {/if}
          <button
            data-on={pane === "story"}
            onclick={() => apply({ ...subject, pane: "story" }, false)}
            disabled={!detail && !featureDetail}
          >
            story
          </button>
          <button
            data-on={pane === "code"}
            onclick={() => apply({ ...subject, pane: "code" }, false)}
            disabled={!file}
          >
            code
          </button>
          {#if file}<span class="fpath">{file.path}</span>{/if}
        </div>

        {#if pane === "session" && session}
          <SessionPicker {sessions} features={info?.features ?? []} current={session.id} onpick={openSessionAt} />
          <Session {session} />
        {:else if pane === "walkthrough" && hasWalkthrough && current && featureDetail?.id === current.id}
          <Walkthrough
            feature={featureDetail}
            current={selected}
            detail={detail}
            onstep={walkthroughAt}
            onanchor={open}
            onconnection={walkthroughConnection}
          />
        {:else if pane === "story" || !file}
          {#if edge}
            <Edge {edge} onselect={select} onanchor={open} />
          {:else if detail}
            <Story {detail} {titles} onnavigate={navigate} onanchor={open} />
          {:else if featureDetail}
            <Feature {featureDetail} onnavigate={select} />
          {:else}
            <div class="empty">
              <p>Pick a node.</p>
              <p class="hint">
                Clicking a box reads it; the <code>›</code> on a domain opens the level inside it.
                An arrow has a story too. A story's anchors open the code.
              </p>
              {#if info && info.features.length > 0}
                <p class="hint">
                  The chip in the header lists the stories this bundle tells. Picking one lights the
                  parts it is about and dims the rest.
                </p>
              {/if}
            </div>
          {/if}
        {:else if file}
          <Source buffer={file} />
        {/if}
      </aside>
    </main>
  {/if}
</div>

<style>
  .app {
    display: flex;
    flex-direction: column;
    height: 100%;
  }

  header {
    display: flex;
    align-items: center;
    gap: 18px;
    padding: 0 14px;
    height: 46px;
    border-bottom: 1px solid var(--line);
    background: var(--paper-raised);
    flex: none;
  }

  .folder {
    display: flex;
    align-items: center;
    gap: 6px;
    font: 11.5px var(--mono);
    color: var(--ink-soft);
    background: var(--paper-sunken);
    border: 1px solid var(--line);
    border-radius: 5px;
    padding: 3px 8px;
    max-width: 260px;
    overflow: hidden;
    white-space: nowrap;
    cursor: pointer;
  }
  .folder:hover {
    border-color: var(--line-strong);
  }
  .swap {
    font-size: 9.5px;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: var(--muted);
    border-left: 1px solid var(--line);
    padding-left: 6px;
  }

  .welcome {
    max-width: 42em;
    margin: 0 auto;
    padding: 9vh 32px 40px;
  }
  .welcome h1 {
    font: 400 27px/1.25 var(--serif);
    letter-spacing: -0.01em;
    margin: 0 0 16px;
  }
  .welcome p {
    font: 15px/1.65 var(--serif);
    color: var(--ink-soft);
    margin: 0 0 14px;
  }
  .welcome code {
    font: 12.5px var(--mono);
    background: var(--paper-sunken);
    padding: 1px 5px;
    border-radius: 3px;
  }
  .doors {
    display: flex;
    gap: 12px;
    margin: 26px 0 22px;
  }
  .door {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 6px;
    text-align: left;
    padding: 16px 18px;
    border: 1px solid var(--line);
    border-radius: 8px;
    background: var(--paper-raised);
    cursor: pointer;
  }
  .door:hover {
    border-color: var(--accent);
    background: var(--accent-soft);
  }
  .door strong {
    font: 600 13.5px var(--sans);
    color: var(--ink);
  }
  .door span {
    font: 12px/1.5 var(--sans);
    color: var(--muted);
  }
  .foot {
    font-size: 12.5px !important;
    color: var(--muted) !important;
  }
  .spec {
    font: 11.5px/1.7 var(--mono);
    color: var(--ink-soft);
    background: var(--paper-sunken);
    padding: 14px 16px;
    border-radius: 6px;
    overflow: auto;
  }

  .brand {
    display: flex;
    align-items: center;
    gap: 7px;
  }
  .mark {
    color: var(--accent);
    font-size: 15px;
  }
  .name {
    font: 600 13.5px var(--sans);
    letter-spacing: -0.01em;
  }

  .levels {
    display: flex;
    gap: 4px;
  }
  .levels .n {
    font: 10px var(--mono);
    opacity: 0.6;
  }

  .history {
    display: flex;
    gap: 1px;
  }
  .arrow {
    width: 22px;
    height: 22px;
    display: grid;
    place-items: center;
    font: 14px/1 var(--sans);
    color: var(--muted);
    border-radius: 4px;
  }
  .arrow:hover:not(:disabled) {
    color: var(--ink);
    background: var(--paper-sunken);
  }
  .arrow:disabled {
    opacity: 0.28;
  }
  .up {
    font-size: 12px;
  }

  .crumbs {
    display: flex;
    align-items: center;
    gap: 2px;
    font: 12px var(--mono);
    min-width: 0;
    overflow: hidden;
  }
  .crumb {
    color: var(--muted);
    padding: 2px 5px;
    border-radius: 4px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .crumb:hover {
    color: var(--ink);
    background: var(--paper-sunken);
  }
  .crumb.here {
    color: var(--ink);
    font-weight: 500;
  }
  .sep {
    color: var(--line-strong);
    flex: none;
  }

  .right {
    margin-left: auto;
    display: flex;
    align-items: center;
    gap: 12px;
  }
  .session-chip {
    display: flex;
    align-items: center;
    gap: 6px;
    font: 11px var(--sans);
    color: var(--ink-soft);
    background: var(--paper-sunken);
    border: 1px solid var(--line);
    border-radius: 999px;
    padding: 3px 10px;
    cursor: pointer;
    max-width: 220px;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .session-chip:hover {
    border-color: var(--accent);
    color: var(--accent);
  }
  .session-chip .dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--accent);
    flex: none;
  }
  .bad {
    font: 11px var(--mono);
    color: var(--danger);
  }

  .tabs,
  .ptabs {
    display: flex;
    gap: 2px;
    background: var(--paper-sunken);
    padding: 2px;
    border-radius: var(--r);
  }
  .tabs button,
  .ptabs button {
    font: 11.5px var(--sans);
    padding: 3px 10px;
    border-radius: 4px;
    color: var(--muted);
  }
  .tabs button[data-on="true"],
  .ptabs button[data-on="true"] {
    background: var(--paper-raised);
    color: var(--ink);
    box-shadow: 0 1px 2px rgb(0 0 0 / 8%);
  }
  .ptabs button:disabled {
    opacity: 0.4;
  }

  main {
    display: flex;
    flex: 1;
    min-height: 0;
  }

  .left {
    display: flex;
    flex-direction: column;
    flex: 1;
    min-width: 0;
    min-height: 0;
  }

  .canvas {
    display: flex;
    flex: 1;
    min-height: 0;
    min-width: 0;
    position: relative;
  }

  /* The map just re-read the workspace. A hairline that fades says so
     without moving anything: an event is not a place, and a picture that
     jumped to announce itself would cost the reader their bearings. */
  .canvas.touched::after {
    content: "";
    position: absolute;
    inset: 0 0 auto 0;
    height: 2px;
    background: linear-gradient(90deg, transparent, var(--accent), transparent);
    animation: live 900ms ease-out;
    pointer-events: none;
  }

  @keyframes live {
    from {
      opacity: 0;
      transform: scaleX(0.3);
    }
    20% {
      opacity: 0.9;
      transform: scaleX(1);
    }
    to {
      opacity: 0;
    }
  }

  .dragging {
    cursor: col-resize;
    user-select: none;
  }
  .dragging :global(*) {
    cursor: col-resize !important;
  }

  .splitter {
    width: 9px;
    touch-action: none;
    user-select: none;
    flex: none;
    cursor: col-resize;
    background: var(--line);
    background-clip: content-box;
    padding: 0 3px;
    border: none;
    transition: background 120ms;
  }
  .splitter:hover,
  .splitter:focus-visible {
    background: var(--accent);
    outline: none;
  }

  aside {
    display: flex;
    flex-direction: column;
    flex: none;
    border-left: 1px solid var(--line);
    background: var(--paper);
    min-width: 0;
    min-height: 0;
    overflow: hidden;
  }

  .ptabs {
    align-items: center;
    margin: 8px 10px 0;
    align-self: flex-start;
  }
  .fpath {
    font: 10px var(--mono);
    color: var(--muted);
    margin-left: 8px;
    max-width: 200px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .empty {
    padding: 40px 28px;
    color: var(--muted);
    font: 15px/1.6 var(--serif);
  }
  .empty p {
    margin: 0 0 12px;
  }
  .hint {
    font-size: 13px;
    color: var(--line-strong);
  }

  .loading {
    padding: 40px;
    color: var(--muted);
  }

  .error {
    padding: 32px 40px;
    max-width: 60em;
  }
  .error pre {
    background: var(--paper-sunken);
    padding: 12px;
    border-radius: var(--r);
    overflow: auto;
    font: 12px var(--mono);
  }
</style>
