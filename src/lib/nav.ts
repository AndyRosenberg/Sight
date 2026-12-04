/**
 * Where you are, and how you got there.
 *
 * Sight has two ways back and they are not the same thing:
 *
 *   up      follows the hierarchy. A node id is a path — `core.layout` is
 *           inside `core` — so "up" is derived, never stored, and always
 *           available.
 *   back    follows the session. It is what you were looking at before,
 *           which the hierarchy cannot tell you.
 *
 * Obsidian needs a plugin to get the first one because a wiki link is a
 * flat edge with no type. Here the id is already a path and every edge
 * already has a kind, so the trail is a projection of the model.
 *
 * The URL is the subject, so session history is the browser's history.
 * Nothing in this file keeps a stack: `pushState` and `popstate` do, and
 * that is one fewer thing that can disagree with the address bar.
 */

export interface Subject {
  level: number;
  scope: string | null;
  node: string | null;
  view: "flow" | "dsm" | "outline";
  pane: "story" | "code" | "session";
  /** `flow` nests by importance to what happens; `structure` by folder. */
  layout: "flow" | "structure";
  /** `from|to|kind` when the subject is a connection rather than a node. */
  edge: string | null;
  /** The session on screen, when the session pane is open. A session is a
   *  place in the work, so it belongs in the address bar like any other. */
  session: string | null;
  /** Where the story starts, when a link says so. The bundle's walk decides
   *  on its own, so this is only ever set by a link. */
  from: string | null;
  /**
   * Which end of the story to read from. A flow is the same system read
   * either way, and this is a parameter of the request, not a switch: it
   * belongs in the address bar and nowhere in the chrome.
   */
  direction: "top_down" | "bottom_up" | null;
  /** The story being read. A feature is a reading of the system, not a
   *  filter: flipping to another one changes which boxes are lit and what
   *  the pane says, and the address bar records which reading you are in. */
  feature: string | null;
}

export const HOME: Subject = {
  level: 1,
  scope: null,
  node: null,
  view: "flow",
  pane: "story",
  layout: "flow",
  edge: null,
  session: null,
  from: null,
  direction: null,
  feature: null,
};

export function fromQuery(search: string): Subject {
  const p = new URLSearchParams(search);
  const level = Number(p.get("level")) || 1;
  return {
    level,
    scope: p.get("scope") || null,
    node: p.get("node") || null,
    view: p.get("view") === "outline" ? "outline" : p.get("view") === "dsm" ? "dsm" : "flow",
    pane:
      p.get("pane") === "code" ? "code" : p.get("pane") === "session" ? "session" : "story",
    layout: p.get("layout") === "structure" ? "structure" : "flow",
    edge: p.get("edge") || null,
    session: p.get("session") || null,
    from: p.get("from") || null,
    direction:
      p.get("direction") === "bottom_up"
        ? "bottom_up"
        : p.get("direction") === "top_down"
          ? "top_down"
          : null,
    feature: p.get("feature") || null,
  };
}

export function toQuery(s: Subject): string {
  const p = new URLSearchParams();
  if (s.level !== 1) p.set("level", String(s.level));
  if (s.scope) p.set("scope", s.scope);
  if (s.node) p.set("node", s.node);
  if (s.view !== "flow") p.set("view", s.view);
  if (s.pane !== "story") p.set("pane", s.pane);
  if (s.layout !== "flow") p.set("layout", s.layout);
  if (s.edge) p.set("edge", s.edge);
  if (s.from) p.set("from", s.from);
  if (s.direction) p.set("direction", s.direction);
  if (s.feature) p.set("feature", s.feature);
  // Only while the session pane is open: the pane you are not reading
  // is not part of where you are.
  if (s.session && s.pane === "session") p.set("session", s.session);
  return p.toString();
}

/** The same subject, written to the address bar, optionally as a new entry. */
export function write(s: Subject, push: boolean) {
  const query = toQuery(s);
  const url = query ? `?${query}` : location.pathname;
  if (push) history.pushState({ subject: s }, "", url);
  else history.replaceState({ subject: s }, "", url);
}

export interface Crumb {
  /** The id this crumb stands for, or null for the root. */
  id: string | null;
  label: string;
  /** True for the last crumb, which is where the reader already is. */
  here: boolean;
}

/**
 * The trail from the whole system down to whatever is in focus.
 *
 * The deepest of the scope and the selected node decides how many crumbs
 * there are, so a domain you have opened and a node you have selected
 * cannot produce two different trails at once.
 */
export function trail(scope: string | null, node: string | null, titles: Map<string, string>): Crumb[] {
  const deepest = [scope, node].filter(Boolean).sort((a, b) => b!.length - a!.length)[0] ?? null;
  const crumbs: Crumb[] = [{ id: null, label: "everything", here: deepest === null }];
  if (!deepest) return crumbs;

  const parts = deepest.split(".");
  for (let i = 1; i <= parts.length; i += 1) {
    const id = parts.slice(0, i).join(".");
    crumbs.push({
      id,
      label: titles.get(id) ?? humanize(parts[i - 1]),
      here: id === (node ?? scope),
    });
  }
  return crumbs;
}

/** `symbol-index` and `symbol_index` both read as `Symbol index`. */
function humanize(segment: string): string {
  const words = segment.replace(/[-_]+/g, " ").trim();
  return words.charAt(0).toUpperCase() + words.slice(1);
}

/** Up one step in the hierarchy. The root has nowhere to go. */
export function parentOf(scope: string | null, node: string | null): string | null {
  const deepest = [scope, node].filter(Boolean).sort((a, b) => b!.length - a!.length)[0];
  if (!deepest) return null;
  const parts = deepest.split(".");
  return parts.length > 1 ? parts.slice(0, -1).join(".") : null;
}
