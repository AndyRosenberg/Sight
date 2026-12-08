# Roadmap

Each phase ends with something usable, not a layer of scaffolding. The vertical slice comes before breadth.

The checklist for cutting a tag lives in [release](release.md), because "done" is a claim about the format, not about the app.

## Where this is

Measured against the phases below, not against ambition.

| Phase | State | What exists | What is missing |
|---|---|---|---|
| 0 — Spec and skeleton | **done** | Repo, docs, twelve ADRs, `mise.toml`, git | — |
| 1 — Format and validator | **mostly** | Loader, index, validator, prose lint, budgets, `check`, `levels`, `view`, `nodes`, `show`, `brief`, `new feature`, `init`, `install`, fixture tests | `resolve`, `symbols`, `index --json`, git diff and coverage, golden diagnostics |
| 2 — Vertical slice | **partly** | Tauri window, folder picker, onboarding, slice rendering, `flow`, `outline`, story pane, source pane with anchor scroll, breadcrumbs and history | Editable buffer, tabs, file tree, Lezer highlighting, feature picker, conflict-safe save |
| 3 — Visual layer and coverage | **partly** | Levels, density budget, `flow` and `dsm` and `outline`, layout in Rust, authored leaf positions | Renderer switch above 2,000 elements, diff overlay, coverage panel, diagnostics panel, `matrix` and `timeline` for the runtime kinds, command palette |
| 4 — Live mode | **partly** | The socket, `sight emit`, and a window that refetches on an event | The status strip, decision files answered in the app |
| 5 — Multi-window | not started | `?subject=` in the URL is already how a window states its subject | Window creation, dedupe, geometry, restore |
| 6 — Language depth | not started | The anchor grammar and the kind list | tree-sitter, LSP, formatters |
| 7 — Authoring and compose | not started | `sight brief` on stdout | In-app editing with live lint, the compose runner |
| 8 — Hardening and release | **partly** | Empty and broken bundle states, onboarding, the CLI inside the app bundle | Signing, notarization, CI, scale tests, a second reader |

## Commands the documents name

The binary has thirteen verbs. The design documents name a few more, and a reader who types one deserves to know before they try. This table is the whole list; a verb that is not here is not a plan.

| Verb | State |
|---|---|
| `check`, `levels`, `view`, `nodes`, `show`, `brief`, `new`, `session`, `spec`, `init`, `install`, `serve`, `app`, `emit` | built |
| `resolve`, `symbols` | phase 6 — the language layer |
| `index` | phase 1 — a snapshot for tooling |
| `select` | phase 3 — selectors bound the brief |
| `migrate` | after 1.0 — the format has not moved yet |
| `watch` | removed by [ADR 0007](decisions/0007-event-transport.md); the name survives only in that decision's history |

The vertical slice is real: `sight check` passes on this repository, the app draws all 57 nodes of it, and every box you can click has a story and an anchor. Editing and live mode are real too. What is not real yet is the language layer — the thing that lets the anchor grammar find a symbol in any of the fifteen languages without a person checking the line — and the decision half of live mode, where a blocking question reaches a human and an answer comes back.

## Phase 0 — Spec and skeleton

**Status:** done.

- [x] Repo, docs, `mise.toml`, `.gitignore`, git init.
- [x] Lock the open decisions in `PLAN.md`.
- [x] Exit: the format and narrative contracts are agreed; `mise install` works.

## Phase 1 — Format and validator

**Size:** M · **No UI yet.**

- [x] Rust workspace: `sight-core`, `sight-cli`.
- [x] Schema types, loader, in-memory index.
- [x] Validator: ids, anchors, links, edge kinds, layout references.
- [x] Runtime surface: the six non-code kinds, their required facts, `decl:` anchors, and the five coverage checks.
- [x] Narrative lint: budgets, banned phrases, bullet lists, link checks.
- [ ] Git diff + coverage.
- CLI:
  - [x] `sight init` — create `.sight/workspace.toml`.
  - [x] `sight check` — diagnostics, exit codes.
  - [ ] `sight index --json` — snapshot for tooling.
  - [ ] `sight resolve <anchor> --json` — typed anchor resolution, including `decl:` keys.
  - [ ] `sight symbols <path> --json` — symbol tree.
  - [x] `sight brief <feature>` — agent-facing Markdown.
  - [x] `sight new feature <slug>` — scaffold a feature folder.
  - [x] `sight install` — put the command on the path.
- [x] Fixture workspaces and golden diagnostics (`crates/sight-core/tests/bundle.rs`).
- [x] Write Sight's own `.sight/` for the core modules.
- [x] An example bundle that is not this repository (`examples/ledger/`), checked in CI.

**Exit:** `sight check --strict` passes on Sight. Broken fixtures fail with messages that name the file and the fix. `sight brief` is good enough to hand to a coding agent without edits.

## Phase 2 — Vertical slice UI

**Size:** M · **Single window, editable.**

- [x] Tauri + Svelte shell; open a workspace and render a slice.
- [ ] File tree, tabs, CodeMirror buffer and view, save with hash conflict detection.
- [x] Highlighting, hand-rolled and language-neutral, enough to read the code pane.
- [x] Visual `flow` view with computed layout, narrative `prose` view, code view.
- [ ] Lezer highlighting for Rust, TypeScript, JavaScript, Python, and Ruby. Tree-sitter symbols start with Rust and TypeScript; Ruby joins the full loop before v0.
- [x] Click node → narrative. Click anchor → source at the symbol. [ ] Edit either.
- [x] The app re-reads the bundle on open and on a change of subject, and flags files changed outside Sight.
- [x] The pipeline is viewport-shaped from the start: one slice per level, layout in Rust, no model across IPC.

**Exit:** open Sight, select `000-base-editor`, see the flowchart, click a node, read the story, click an anchor, edit the code, save, and see the visual layer stay consistent. Every byte comes from real files.

## Phase 3 — Visual layer and coverage

Scale lands here, because the visual layer is where it is felt.

- [x] Levels: coarsen by id depth, lift edges, density budget, default level.
- [x] `dsm` view: block matrix, bands by domain, direction shown by colour.
- [x] `outline` view: complete grouped list.
- [ ] Renderer switch: SVG below two thousand drawn elements, instanced canvas above.
- [x] Layout in Rust for one level, derived from the tree.
- [x] `sight levels` and `sight view --level` for the CLI, so a disputed default is a number.

**Size:** L.

- [ ] A solver beyond row packing, hand-position overrides for leaves only.
- [x] Pan/zoom, fit, focus+context, edge labels on hover.
- [ ] Diff overlay: added, changed, removed nodes and edges.
- [ ] Coverage panel: changed files, covered/uncovered, jump to anchor.
- [ ] Diagnostics panel with click-to-file.
- [x] View registry and default selection. `flow` is the first visual view.
- [x] `flow` bands from kind: runtime above, code in the middle, services below.
- [ ] `matrix` view for `config`, `secret`, and `flag`: keys against modules.
- [ ] `timeline` view for `job`: what runs, when, and what overlaps.
- [ ] Command palette over nodes, features, views, and symbols.

**Exit:** understand a real PR's shape without opening an IDE. Uncovered changed files are visible in one glance.

## Phase 4 — Live mode

**Size:** L.

- [ ] The app listens on a local socket; `sight emit` is the one-shot writer. No watcher, no timer.
- Spawned sessions read the same envelope from the child's stdout.
- Status strip: working, waiting, blocked, done.
- Visual updates while the agent writes: node fade-in, edge pulse, current-node outline.
- Decision files: open, choose, rationale, resolve.
- Blocking decision badge in the visual layer; agent resumes on close.
- `sight check --strict` at session end.

**Exit:** run an agent on a feature, watch the flowchart grow, answer a blocking decision, and see the agent continue without a terminal.

## Phase 5 — Multi-window

**Size:** M.

- [x] Subject windows: the URL is the subject, and the app reads it on boot.
- [ ] Deduplication, window registry, geometry persistence, restore on launch.
- [x] Per-window history and breadcrumbs.
- Tombstone when a subject disappears.
- Keyboard navigation.

**Exit:** keep three node windows and one code window open, quit, relaunch, and land back in the same subjects.

## Phase 6 — Language depth

**Size:** L.

- Tree-sitter symbol extraction and anchor resolution for Tier 1 and Tier 2 languages.
- Typed anchors: `path#kind:Symbol`, ambiguity reports, variable and constant nodes.
- LSP bridge: spawn, initialize, diagnostics, definition, references, restart, trust gate.
- Formatter integration and format-on-save.
- Registry capability flags and the `file-level anchor only` state.

**Exit:** Rust, TypeScript, JavaScript, Python, and Ruby get the full loop. Go, C, C++, and Java get highlighting, symbols, and anchors, with LSP where a server is installed.

## Phase 7 — Authoring and compose

**Size:** M.

- Edit stories in-app with live lint and word count.
- View picker; the `decisions` narrative view is the first second view.
- Atomic saves, conflict detection when the file changed on disk.
- `sight brief` panel with copy and "open in editor".
- Optional compose runner with approval gate, streaming log, cancel.
- Templates for node story, feature story, beat.

**Exit:** write and validate a story without leaving the app. A compose round-trip with a coding agent produces a map and story that pass `sight check --strict`.

## Phase 8 — Hardening and release

**Size:** M.

- Performance pass against the [scale](scale.md) budgets: 400 ms to first frame at 20,000 nodes, 3 s cold index, 15 ms incremental layout.
- Scale tests at 30, 300, 5,000 and 20,000 nodes, asserting a first frame in each.
- [x] Empty and broken bundle states.
- [x] Onboarding: open a repo, or write the first bundle, and see the CLI offered.
- [ ] Huge-workspace state.
- macOS signing, notarization, CI release.
- Docs and a sample workspace.
- Protocol conformance: a second reader (VS Code extension or Neovim plugin) renders `flow` and resolves one anchor.
- Windows/Linux smoke tests.

**Exit:** signed macOS build. A new user can open a repo and understand a feature in five minutes.

## Dogfooding

Sight is its own first workspace.

- `.sight/` is committed and reviewed with the code.
- Every crate, module, and public type has a node and a story.
- Every branch/PR has a feature folder: `feature.toml`, `map.toml`, `story.md`.
- CI runs `sight check --strict --coverage`.
- The base editor is built in live mode: the visual layer open, the agent writing one node at a time, decisions answered in the app.
- Code comments are limited to tool directives and genuinely non-obvious constraints. Explanatory prose goes in `.sight/`.
- Source layout follows the same rule as the format: one subject per folder, one concern per file.
- The docs in `docs/` follow the same rule: one concern per file, no duplication.

If a `.sight/` story is painful to write, that is a signal about the code, not the format. Fix the boundary.

## Risks

| Risk | Mitigation |
|---|---|
| Narrative slop | Hard budgets, banned phrases, rewrite test, human review gate. |
| Stale stories | Coverage check, stale-by-git warning, CI strict mode. |
| Graph hairball | Feature-scoped maps, focus+context, edge budget, no whole-repo view by default. |
| View proliferation | One registry, one model, defaults per layer, unknown types fall back. |
| Live event storms | Coalesce bursts, refetch resources, never trust payloads as state. |
| Protocol drift | Versioned resources, stable diagnostic codes, `sight spec` generated from schema. |
| Anchor drift | Symbol-based anchors, validator, file-level fallback, broken-anchor UI. |
| Over-modeling | Small node and edge vocabulary, schema version, no custom DSL. |
| Multi-window state bugs | Label dedupe, registry, tombstone, restore tests. |
| Compose security | No shell, explicit approval per workspace + command hash. |
| Scope creep into an IDE | No debugger, terminal, or build-system UI in v1; external tools remain the escape hatch. |
| Slow snapshots | Lazy stories/source, pagination threshold, performance budget. |
| Format lock-in | Plain files, documented schema, `sight migrate` path. |

## Measures of success

- Time from opening a feature to identifying the riskiest node.
- Percentage of changed files covered by anchors.
- Number of node stories that pass lint on the first write.
- Number of explanatory code comments removed.
- Whether a reviewer can explain the change without reading the diff line by line.
- Time from a blocking decision opening to the agent resuming.
- Latency from an agent write to a visible node or edge change.
