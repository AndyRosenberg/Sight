# Architecture

## Stack

- **Shell:** Tauri 2 (Rust)
- **UI:** Svelte 5 + Vite + TypeScript
- **Core:** Rust workspace with `sight-core` and `sight-cli`
- **Storage:** files only. `.sight/` is the database.
- **Git:** shell out to the `git` binary
- **Visual layer:** SVG + ELK layered layout, in a Web Worker
- **Live:** local socket owned by the app; `sight emit` as the writer
- **IPC:** `interprocess::local_socket` (Unix socket / Windows named pipe)
- **Code:** CodeMirror 6, editable
- **Markdown:** markdown-it + DOMPurify
- **Search:** MiniSearch over the in-memory index

No SQLite. No server. No network calls in the core.

## Workspace layout

```text
sight/
├── Cargo.toml                 # workspace
├── crates/
│   ├── sight-core/            # schema, load, validate, lint, anchors, git, brief
│   └── sight-cli/             # thin CLI over sight-core
├── src-tauri/                 # Tauri shell, commands, windows, event listener
├── src/                       # Svelte app
└── .sight/                    # Sight describing itself
```

## Core modules

| Module | Responsibility |
|---|---|
| `schema.rs` | Serde types for every TOML file. No I/O. |
| `workspace.rs` | Walk `.sight/`, parse, build `Index`, expose `Snapshot`. |
| `validate.rs` | Referential integrity, id/path matching, anchor existence. |
| `narrative.rs` | Word budgets, banned phrases, link validation, lint diagnostics. |
| `anchors.rs` | Resolve `path#kind:Symbol` to a range; report missing, ambiguous, and drift. |
| `views.rs` | View registry, view schema, default selection, fallback. |
| `decisions.rs` | Read and write decision files; open/blocking queries. |
| `git.rs` | Parse `git diff --name-status`, `git log -1 --format=%ct`. |
| `coverage.rs` | Map changed files to anchors; compute covered ratio. |
| `brief.rs` | Render the agent-facing Markdown brief for a feature. |
| `error.rs` | One diagnostic type, one exit-code mapping. |

`Workspace` is pure: given a root, it returns either a `Snapshot` or diagnostics. It never writes. Mutations (`save_story`, `save_buffer`) are separate functions that write atomically and return a fresh snapshot.

## Editor and language modules

| Module | Responsibility |
|---|---|
| `editor/buffer` | Authoritative text, version, dirty state, hash, conflict-safe save. |
| `editor/view` | CodeMirror pane state: selections, decorations, folds, scroll, undo. |
| `editor/tabs` | Tabs, splits, focus, close-with-dirty handling. |
| `editor/search` | Find, replace, project search. |
| `language/registry` | Path → language, capability flags, server and formatter descriptors. |
| `language/syntax` | Lezer highlighting in the webview. |
| `language/symbols` | Tree-sitter definitions and `path#kind:Symbol` ranges in Rust. |
| `language/lsp` | Server lifecycle, JSON-RPC bridge, diagnostics, definition, references. |
| `language/format` | Format-on-save and explicit format commands. |

## View modules

| Module | Responsibility |
|---|---|
| `view.registry` | Registered types, layer, source compatibility, fallback. |
| `map.canvas` | The v1 `flow` renderer: SVG surface, state, badges, zoom. |
| `story.render` | The v1 `prose` renderer: story, beats, links. |
| `editor.view` | The v1 `source` renderer: CodeMirror at an anchor. |
| `live.stream` | Event subscription, coalescing, status strip. |
| `live.decisions` | Decision badge, options, choice, rationale. |

A view type is data. The renderer asks the registry for the type, then mounts the matching component. Unknown types fall back to the layer default.

## Data flow

1. App starts, resolves the last workspace or shows a picker.
2. `Workspace::open(root)` mmaps `.sight/index.bin`, or builds it if missing or stale by generation. Parsing happens at build time, not at open time.
3. `validate` and `narrative::lint` produce diagnostics from the index.
4. The UI asks for a **slice** — scope, level, viewport, selector — never the model. Geometry crosses the boundary as typed arrays, labels as one interned string table. See [scale](scale.md).
5. Stories and source are fetched on demand. Neither is ever in a slice.
6. The app binds `.sight/run/<workspace-hash>.sock` and accepts event envelopes from `sight emit` or from a spawned agent's stdout.
7. Each event is forwarded to the webview as `sight://live`. The UI refetches everything it is showing, through the same calls a click makes, and never trusts an event payload as state.
8. A burst of events becomes one read: the window waits for the burst to finish arriving, then reads once. A missed line costs a stale picture, never a wrong one, and coming back to the window reads again.
9. Open windows keep their subject; if it vanished, they show a tombstone.
10. Story, decision, and source saves are atomic (write temp, rename), revalidated, then broadcast.

## Slice shape

There is no whole-model payload. Two shapes cross the boundary:

```ts
// Small, JSON, control.
type WorkspaceInfo = {
  name: string; root: string; generation: number;
  levels: LevelSummary[];      // nodes, edges, degree, within_budget, default
  counts: { nodes: number; features: number; diagnostics: number };
};

// Large, binary, geometry.
type Slice = {
  ids: Uint32Array; parent: Uint32Array;
  pos: Float32Array; size: Float32Array;
  kind: Uint8Array; state: Uint8Array; flags: Uint8Array;
  edges: Uint32Array; edgeKind: Uint8Array;
  strings: Uint8Array;         // interned labels and titles, once
  total: number;               // before the viewport, for the badge
  truncated: boolean; order: string;
};
```

`total` is what lets a view say "1,240 of 9,312" without the client ever holding 9,312. A command that returns the model does not exist, so no view can accidentally become O(model).

Target: first frame in under 400 ms at 20,000 nodes with a warm index.

## Multi-window model

Every window runs the same SPA with a subject:

```text
index.html?subject=workspace
index.html?subject=feature:000-base-editor
index.html?subject=view:feature:000-base-editor/flow
index.html?subject=node:core.workspace-loader
index.html?subject=code:crates/sight-core/src/workspace.rs#method:Workspace.load
```

- Rust owns window creation, labels, and deduplication.
- Label format: `node--core.workspace-loader` (sanitized). Opening the same subject focuses the existing window.
- `windows.json` stores `{ label, subject, geometry }`; geometry is also handled by `tauri-plugin-window-state`.
- Closing the workspace window quits the app. Node windows are independent and survive reloads.
- Each window keeps its own back/forward stack in `sessionStorage`.
- Keyboard: `⌘[` / `⌘]` history, `⌘↩` open selected node in a new window, `⌘W` close, `/` search.

The workspace window renders the visual layer by default. A feature subject opens its default visual view, the flowchart in v1. Node windows render the narrative view plus the code view. Code windows render a single anchored file. A `view:` subject opens a specific view type. Each window has one job.

## IPC surface

| Command | Purpose |
|---|---|
| `open_workspace(path)` | Load and index a workspace. |
| `get_workspace()` | Counts, levels, generation, diagnostics summary. Small. |
| `get_slice(scope, level, viewport, selector)` | Binary geometry and labels for what is on screen. |
| `get_levels(scope)` | Density per level, and which level is the default. |
| `get_story(subject)` | Markdown for a node, feature, or beat. |
| `save_story(subject, text)` | Atomic write + revalidate. |
| `list_views(subject)` | Registered views for a feature or node, with defaults. |
| `get_view(subject, viewId)` | View data plus layout; the renderer owns pixels. |
| `get_decisions(feature)` | Open and closed decisions. |
| `decide(feature, decisionId, chosen, rationale)` | Atomic decision write + revalidate. |
| `watch_events()` | Subscribe the webview to the local event channel. |
| `resolve_anchor(anchor)` | Typed resolver response. |
| `list_symbols(path)` | Symbol tree for the picker and anchor checks. |
| `save_buffer(path, text, expectedHash)` | Conflict-safe code or narrative save. |
| `get_source(path, symbol?)` | File text + resolved line range. |
| `run_check(strict)` | Diagnostics with exit semantics. |
| `get_brief(feature)` | Agent brief as Markdown. |
| `compose(feature)` | Optional; spawn configured agent, stream events. |
| `open_window(subject)` | Create or focus a subject window. |

Commands are small and typed. The UI never reads files directly.

## Compose

Compose is a bridge, not a generator.

1. `sight brief <feature>` emits a Markdown brief: feature metadata, changed files, affected nodes, existing stories, the format contract, the narrative contract, and the exact files to write.
2. In-app, the user can copy the brief or run a configured command.
3. The command runs with `std::process::Command`, no shell, cwd = workspace root, brief on stdin.
4. stdout/stderr stream into the log pane; the visual layer updates from the files, not from the log. The log is secondary. Cancel kills the process.
5. On exit 0, the workspace reloads and the final check runs. On non-zero, the log stays open.
6. A command from `workspace.toml` is arbitrary code execution. The first run per workspace requires explicit approval; the approval is stored by workspace path + command hash.

Default is no command. The app is fully useful with copy-paste.

## Live mode

- The agent writes `.sight/` and source in small steps, then calls `sight emit` once per step.
- The visual layer updates by refetching the affected node, map, or view. It never trusts an event payload as state.
- A blocking decision is a file. The agent writes `status = "open"` and stops; the human chooses in the app; the app writes `status = "decided"` and `chosen`; the next turn or brief reveals it.
- A crashed agent leaves a valid workspace. The map shows what was written, and the check says what is missing.

## Event transport

- One listener per workspace, keyed by a hash of the absolute path, so two windows cannot disagree.
- The socket file lives in `.sight/run/` with owner-only permissions and is unlinked on clean shutdown.
- Bind failure on a stale socket unlinks and rebinds once, then reports.
- A connection is a stream of newline-delimited envelopes; the first exchange is a state read.
- `sight emit` connects, writes one line, closes, exits 0. No listener is exit 0, not an error.
- There is no watcher thread and no polling timer in the app. An event, window focus, and opening a workspace are the re-read triggers, and all three call the same read.

## Testing

- **Rust unit tests:** schema round-trip, id/path matching, link parsing, word budgets, banned phrases, anchor resolution, view registry, decision writes, event coalescing, git output parsing, coverage math.
- **Fixture workspaces:** `crates/sight-core/tests/fixtures/` with one valid workspace and one broken workspace per error class.
- **Golden diagnostics:** snapshot the diagnostic list, not the message text alone.
- **TypeScript tests:** layout adapter, view mounting, markdown link rendering, decision form, command palette ranking.
- **Dogfood CI:** `sight check --strict --coverage` on Sight's own `.sight/`.
- **Manual UX script:** the vertical-slice walkthrough in the roadmap.
- **Later:** Playwright against the Vite dev server with mocked Tauri IPC.

## Performance targets

| Operation | Target |
|---|---:|
| Open workspace, warm index, 20,000 nodes | < 400 ms to first frame |
| Index build, cold, 20,000 nodes | < 3 s |
| Index rebuild, one node changed | < 2 ms |
| Viewport query | < 5 ms |
| Layout, one level | < 200 ms |
| Layout, incremental | < 15 ms |
| Frame, 5,000 drawn elements | < 16 ms |
| Agent write to visible change | < 250 ms |
| Story switch | < 50 ms |
| Source open, 10k lines | < 150 ms |

None of these grows with the model except the cold build. See [scale](scale.md).

## Packaging

- Tauri bundler: `.app` + `.dmg` on macOS first.
- Identifier: `com.sight.app`.
- Windows/Linux buildable but untested until Phase 8.
- Signing and notarization deferred; CI release via `tauri-action` later.

## Deliberate omissions

- No database, cache server, or sync in v1.
- No debugger, terminal, or build-system UI in v1.
- No custom diagram DSL. TOML views are enough.
- No plugin system. The CLI is the extension point.
