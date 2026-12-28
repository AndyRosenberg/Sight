/**
 * The one door between the frontend and the model.
 *
 * Four questions, no more: what is this workspace, what levels does it
 * have, what is on screen at a level, and what does one node say. There is
 * no call that returns the model, which is the point — a view cannot
 * accidentally depend on a whole-graph payload if the payload does not
 * exist.
 *
 * Two hosts answer these: Tauri IPC in the desktop app, and `sight serve`
 * in a browser. Same shapes, so there is no web mode to keep in sync.
 */

/** A feature in the index: enough to list it, not the story itself. */
export interface FeatureInfo {
  id: string;
  title: string;
  objective: string | null;
  status: string;
  walk: Walk;
  views: ViewInfo[];
}

export interface WorkspaceInfo {
  name: string;
  repo: string;
  root: string;
  nodes: number;
  domains: number;
  features: FeatureInfo[];
  /** The workspace's walk. A feature may name a smaller one. */
  walk: Walk;
  diagnostics: Diagnostic[];
  errors: number;
}

/**
 * Where a story starts. `entry` is the user's action, `root` is the atomic
 * thing everything else is made of, and both are node ids.
 */
export interface Walk {
  entry: string | null;
  root: string | null;
}

export interface Diagnostic {
  severity: "error" | "warning" | "info";
  code: string;
  file: string | null;
  message: string;
}

export interface LevelRow {
  level: number;
  nodes: number;
  edges: number;
  degree: number;
  max_degree: number;
  within_budget: boolean;
  default: boolean;
}

export interface SliceNode {
  id: string;
  title: string;
  /** One sentence on what this part does, in its author's words. */
  summary: string;
  kind: string;
  band: "runtime" | "code" | "service";
  state: "added" | "changed" | "removed" | "unchanged";
  depth: number;
  children: number;
  has_children: boolean;
  internal: number;
  /** The primary anchor's path, or empty. Lets a view filter by folder. */
  path: string;
  /**
   * How important this box is to the flow: zero is the outermost box, the
   * story itself, and each step in is something the flow needs. `null` means
   * the flow never reaches it, and the view draws it apart.
   */
  distance: number | null;

  /** This box is part of the feature being read. Others are dimmed, not hidden. */
  in_feature: boolean;
  x: number;
  y: number;
  w: number;
  h: number;
}

export interface SliceEdge {
  from: string;
  to: string;
  kind: string;
  count: number;
  state: string;
  /** The condition on this path, empty when it is always taken. */
  when: string;
  /** `one` or `many`, when the edge stands for a single relation. */
  cardinality: "one" | "many" | null;
  optional: boolean;
  /** Prose exists for this arrow, so it is worth opening. */
  has_story: boolean;
  /** The declared edge behind this arrow, when there is exactly one. A coarse
   *  level draws the pair of boxes; the story belongs to the declared edge. */
  source: string;
  target: string;
}

export interface Slice {
  level: number;
  nodes: SliceNode[];
  edges: SliceEdge[];
  density: { nodes: number; edges: number; degree: number; max_degree: number; within_budget: boolean };
  total: number;
  truncated: boolean;
  order: string;
  bounds: { x: number; y: number; w: number; h: number };
  /** Where the story started. `null` when the layout found the ends itself. */
  origin: string | null;
  /** `top_down` or `bottom_up`: which end of the story this picture is. */
  direction: "top_down" | "bottom_up";
}

export interface Anchor {
  path: string;
  symbol: string | null;
  planned: boolean;
  lines: [number, number] | null;
  /** Where the symbol is, resolved by the same rule `check` uses. */
  line: number | null;
}

export interface NodeDetail {
  id: string;
  kind: string;
  title: string;
  summary: string;
  tags: string[];
  depth: number;
  story: string;
  children: { id: string; title: string; kind: string }[];
  anchors: Anchor[];
}

/**
 * One feature, read as a story. A feature names the parts it is about, says
 * what came before, what forced the change, and what it cost, and may have
 * beats that walk through it in order.
 */
export interface ViewInfo {
  id: string;
  layer: string;
  type: string;
  title: string;
  source: string;
}

export interface FeatureDetail {
  id: string;
  title: string;
  objective: string;
  status: string;
  story: string;
  beats: { id: string; text: string }[];
  /** The nodes the feature's map names, in the order the beats visit them. */
  cast: { id: string; title: string; kind: string }[];
  views: ViewInfo[];
  /** Present only when the feature declares a walkthrough narrative view. */
  walkthrough: WalkthroughStep[];
}

export interface WalkthroughStep {
  node: { id: string; title: string; kind: string };
  summary: string;
  anchors: Anchor[];
  beat: { id: string; text: string } | null;
  connections: ConnectionRef[];
}

export interface ConnectionRef {
  from: string;
  to: string;
  from_title: string;
  to_title: string;
  kind: string;
  label: string | null;
  when: string | null;
}

export interface EdgeDetail {
  from: string;
  to: string;
  from_title: string;
  to_title: string;
  kind: string;
  label: string | null;
  story: string | null;
  when: string | null;
  cardinality: "one" | "many" | null;
  optional: boolean;
  declared_in: string;
  /** The code that decides this relation, when the map names it. */
  anchors: Anchor[];
}

export interface SessionInfo {
  id: string;
  title: string;
  status: string;
  actor: string | null;
  started: string | null;
  base: string | null;
  feature: string | null;
  story: string | null;
  beats: { id: string; text: string }[];
  dir: string;
}

export interface SourceFile {
  path: string;
  text: string;
  /** Fingerprint of the bytes shown. A save sends it back as `expect`. */
  sha: string;
}

/**
 * The commands that write, and the route each one is. Everything else is a
 * question and goes in a query string; a save carries a body, because a
 * file is not a parameter.
 */
const WRITES = new Map([["write_file", "write"]]);

/** True when the window is the desktop app rather than a browser tab. */
export const inTauri = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

async function call<T>(command: string, args: Record<string, unknown> = {}): Promise<T> {
  if (inTauri) {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke<T>(command, args);
  }
  // A save is the one call that carries a body rather than a query, so it
  // is the one call whose route is not its command name. Keeping that fact
  // here is what lets both hosts be an implementation detail of this
  // function instead of a difference its callers have to know about.
  const route = WRITES.get(command);
  if (route) {
    const response = await fetch(`/api/${route}`, {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify(args),
    });
    if (!response.ok) {
      const body = await response.json().catch(() => ({ error: response.statusText }));
      throw new Error(body.error ?? response.statusText);
    }
    return response.json() as Promise<T>;
  }
  // IPC takes one `query` object; HTTP wants its fields flat. Flattening
  // here is what keeps the two hosts from needing different call sites.
  const query = new URLSearchParams();
  const flat: Record<string, unknown> = { ...args };
  if (flat.query && typeof flat.query === "object") {
    Object.assign(flat, flat.query as Record<string, unknown>);
    delete flat.query;
  }
  for (const [key, value] of Object.entries(flat)) {
    if (value !== undefined && value !== null) query.set(key, String(value));
  }
  const response = await fetch(`/api/${command}?${query}`);
  if (!response.ok) {
    const body = await response.json().catch(() => ({ error: response.statusText }));
    throw new Error(body.error ?? response.statusText);
  }
  return response.json() as Promise<T>;
}

export interface SliceQuery {
  level: number;
  scope?: string | null;
  feature?: string | null;
  limit?: number;
  /** A node id to start the story from. Everything nests inside it. */
  from?: string | null;
  /**
   * Which end of the story to read from. Omit it and the reading's own flow
   * view decides, and failing that the picture starts at the surface.
   */
  direction?: "top_down" | "bottom_up" | null;
}

export const workspace = () => call<WorkspaceInfo>("workspace");
export const levels = () => call<LevelRow[]>("levels");
export const slice = (query: SliceQuery) => call<Slice>("slice", { query });
export const node = (id: string) => call<NodeDetail>("node", { id });
export const feature = (id: string) => call<FeatureDetail>("feature", { id });
export const source = (path: string) => call<SourceFile>("source", { path });

/**
 * A save carries the fingerprint it was opened with, so a file that moved
 * on disk is refused rather than overwritten. `expect: ""` means the editor
 * has decided to write anyway.
 */
export const writeFile = (path: string, text: string, expect: string) =>
  call<SourceFile>("write_file", { path, text, expect });
export const edge = (from: string, to: string, kind: string) =>
  call<EdgeDetail | null>("edge", { from, to, kind });
export const sessions = () => call<SessionInfo[]>("sessions");

/**
 * Opening a folder is the only thing that changes what the window is
 * looking at. In a browser there is no folder to pick, so the bundle is
 * whatever `sight serve` was pointed at and these two throw.
 */
export const openBundle = (path: string) =>
  call<WorkspaceInfo>("open_bundle", { path });
export const initBundle = (path: string) =>
  call<WorkspaceInfo>("init_bundle", { path });
export const currentBundle = () => call<string | null>("current_bundle");

/**
 * A notification that something on disk changed.
 *
 * The shape is the protocol's envelope (`docs/live.md`), and the rule that
 * goes with it: this is a doorbell, not the state. Whatever it says, the
 * answer is to refetch through the calls above — a payload is a hint about
 * what to look at, never a substitute for looking.
 */
export interface LiveEvent {
  seq: number;
  ts: string;
  type: string;
  subject: string;
  payload: unknown;
}

/**
 * Listen for live events, and hand back the way to stop listening.
 *
 * Only the desktop app has a socket to listen on. A browser tab is served by
 * `sight serve`, which is one request per connection and no channel to push
 * on, so a tab simply never hears anything — and a tab that reloaded when it
 * felt like it would be a timer, which is the thing live mode exists to
 * avoid.
 */
export async function onLive(handler: (event: LiveEvent) => void): Promise<() => void> {
  if (!inTauri) return () => {};
  const { listen } = await import("@tauri-apps/api/event");
  const stop = await listen<LiveEvent>("sight://live", (e) => handler(e.payload));
  return stop;
}

/** Where the command line is, and where it would go. */
export interface CliStatus {
  /** Where `sight` resolves in this process's PATH, which is not the shell's. */
  found: string | null;
  /** Whether the link exists at `target` — the thing the button just wrote. */
  linked: boolean;
  target: string;
  target_on_path: boolean;
  path_line: string;
  /** The window binary beside the command, when the bundle shipped one. */
  window: string | null;
}

export const cliStatus = () => call<CliStatus>("cli_status");
export const installCli = () => call<CliStatus>("install_cli");
