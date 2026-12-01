# Sight — Execution Plan

**Where this is:** the vertical slice runs. `sight check .` passes on this repository, the desktop app opens it, draws all 48 nodes as a flow, a matrix, or a list, and drills from a box to its story to the anchored code. The command line installs itself onto the path and ships inside the app bundle. What is missing is the editor half: an editable buffer, live mode, and the language layer. See [the roadmap](docs/roadmap.md) for the phase-by-phase state.

## Thesis

LLM-assisted coding made writing cheap and understanding expensive. The bottleneck is no longer producing a change; it is reconstructing the shape of a change after the fact — what was true before, what forced a decision, what the code now looks like, and what it costs to live with.

Sight makes that shape visible at three layers:

1. **Visual** — the architecture of the feature as a view, a flowchart first: which nodes exist, how they connect, what changed.
2. **Narrative** — a short, well-written story for the feature, each node, and each step of the walkthrough. Prose is the first narrative view.
3. **Code** — the anchored code, opened at the symbol the story is talking about.

You start wide, then drill in only as far as you need. Each layer can have more than one view type. The narrative lives in `.sight/` as atomic files. Code stays clean. While an agent works, the visual layer updates live and decisions are files the human can answer.

## The bet

- **Plain files beat a database.** Narratives are reviewable in git, writable by any agent, diffable in a PR, and readable without the app.
- **A producer/consumer split beats an all-in-one AI editor.** The coding agent already has the diff and the context. It writes `.sight` files. Sight reads them fast and deterministically. No API keys, no model lock-in, no hidden state.
- **A small controlled vocabulary beats a general graph.** A short list of node and edge kinds is enough to explain most systems. Constraints keep maps readable.
- **A protocol beats a private format.** The bundle is plain files; the anchor grammar, resolver, views, diagnostics, and events are specified. Any editor can implement them.
- **Progressive disclosure beats a hairball.** The default view is one feature. Domains and nodes appear when you ask for them.
- **Narrative is a first-class artifact with a lint.** "Well written, not slop" is enforced by budgets, banned phrases, link validation, and human review — not by hope.

## What ships in v1

- A `.sight/` protocol with a validator and a CLI (`sight check`, `sight resolve`, `sight symbols`, `sight brief`, `sight index`, `sight emit`).
- A Tauri desktop app that opens on the visual layer: a flowchart of the feature, then the narrative, then the anchored source.
- Live mode: watch an agent build, see nodes and edges change, answer a blocking decision without leaving the map.
- Multi-window drill-down: visual window → narrative window → code pane.
- Diff awareness: changed files, changed nodes, and narrative coverage.
- The runtime surface: jobs, scripts, services, config keys, secrets, and flags as first-class nodes, with a matrix view for cross-cutting keys and a timeline for schedules.
- Scale as a property of the pipeline, not of the user's patience: an mmap'd columnar index, a viewport query, layout in Rust for one level, instanced rendering. The whole application is always visible, in one of three projections — `flow`, `dsm`, `outline` — and none of them refuses to draw.
- An authoring loop: edit a story in the app, lint it live, or hand a `brief` to a coding agent.
- Sight's own `.sight/` describing Sight, checked in CI. Dogfood from day one.

## Decisions locked

| Decision | Choice | Why |
|---|---|---|
| Desktop shell | Tauri 2 | Same stack as Trail; small binary; Rust core. |
| UI | Svelte 5 + Vite + TypeScript | Lean, fast, no component-library tax. |
| Storage | Files only, no DB | Git-friendly; agent-writable; no migration cliff. |
| Data format | TOML for facts, Markdown for prose | Never mix data and narrative in one file. |
| Code anchors | `path#kind:Symbol` | Lines drift; typed symbols survive refactors and reach variables. |
| Visual layer | SVG + ELK, view registry, `flow` first | The top level is visual; more view types are data. |
| Narrative layer | Markdown prose, view registry, `prose` first | Stories are the source; other views arrange them. |
| Live mode | Pushed events over a local socket + decision files | See the system forming and steer it, without a watcher or a timer. |
| Protocol | Versioned resources, anchors, views, events | Any editor can implement; Sight is the first client. |
| Code view | CodeMirror 6, editable | Read and change source in the same loop. |
| Runtime surface | Six node kinds (`job`, `script`, `service`, `config`, `secret`, `flag`) with required facts | A map that omits the cron job and the flag is half a system. |
| Declared anchors | `path#decl:key` | Env vars, flags, and secrets are identified by name, not by symbol. |
| Language layers | Lezer + tree-sitter + optional LSP | Highlight fast, anchor by symbol, add intelligence where a server exists. |
| v0 languages | Rust, TypeScript, JavaScript, Python, Ruby | Ruby is required in v0. |
| Feature kind | Agent chooses `feature`, `bug`, `refactor`, `spike`, `docs` | The objective decides the shape, not a fixed template. |
| Git | Shell out to `git` | The binary is already installed; no libgit2 build pain. |
| Generation | Agent writes `.sight`; app consumes | Keeps quality with the agent that saw the diff. |
| Workspace root | `.sight/` at repo root | One workspace per repo. |

## Open decisions

1. **Hidden `.sight/` or visible `sight/`?** Hidden keeps repo roots clean; visible is easier to discover. Recommended: `.sight/`.
2. **Compose inside the app in v1?** v1 ships `sight brief` + a copy button. Phase 7 adds the configured command with an approval gate. Confirm this split.
3. **Tier 2 and 3 order?** Tier 2 (v1) is Go, C, C++, Java. Tier 3 (v1.x) is C#, PHP, Swift, Kotlin, Scala, SQL. Confirm.
4. **One feature per branch/PR?** Recommended, with the agent choosing the kind and objective.

## First three moves

1. ~~Lock the open decisions above.~~ Done — the answers are the ADRs in `docs/decisions/`.
2. ~~Scaffold the Rust workspace (`sight-core`, `sight-cli`) and implement the format + validator with fixture tests.~~ Done — `sight check` is the contract, and `crates/sight-core/tests/bundle.rs` holds the fixtures.
3. Build the single-window vertical slice against Sight's own `.sight/`: open the base-editor flowchart, click a node, read its story, click an anchor, edit and save the file. — Three of five done; editing and saving are the remaining half.

## What the slice proved, and what it cost

The three layers do map onto three real files: a node is a folder, its story is a sibling Markdown file, and its anchor is a typed symbol reference. Nothing needed a DSL. The picture is a projection of the ids, so no view ever holds state the model does not.

The cost was in the places where a picture implies a model. A hull drawn around children is a claim about containment, so it cannot be authored by hand without going stale. A level that shows everything down to a depth draws parents *and* children, so "the same node at two levels" is the normal case and not an error. A planned anchor is a promise that expires the moment the file appears — which is why `sight check` now warns about it (`anchor.built`).

## Documents

- [Product](docs/product.md) — the problem, the experience, the principles.
- [The Sight Protocol](docs/protocol.md) — resources, anchors, resolver, views, diagnostics, events.
- [Views](docs/views.md) — visual and narrative view types, one model.
- [Levels](docs/levels.md) — the whole application, coarsened by id depth.
- [Selection](docs/selection.md) — selectors: scope, facets, radius, limit.
- [Scale](docs/scale.md) — the viewport-shaped pipeline, index, renderer, budgets.
- [Live mode](docs/live.md) — watch the agent build and answer decisions.
- [File format](docs/format.md) — the `.sight/` tree and every schema.
- [Narrative standard](docs/narrative.md) — how to write a story that is not slop.
- [The Sight standard](docs/standard.md) — the invariants that make the format a standard.
- [Is this sound?](docs/soundness.md) — what is proven, what is not, and the experiments that decide.
- [Agent contract](docs/agent-spec.md) — the short, example-led spec an agent follows.
- [Languages](docs/languages.md) — 15 languages, three layers, tiers.
- [Keymap](docs/keymap.md) — actions, contexts, presets, shortcuts.
- [Architecture](docs/architecture.md) — stack, modules, data flow, windows.
- [Decisions](docs/decisions/) — ADRs for the protocol, full editor, agent contract, language scope, live mode, views, runtime surface, selection, levels, and viewport cost.
- [Roadmap](docs/roadmap.md) — phases, exit criteria, risks, dogfooding.
- [References](docs/references.md) — Zed, VS Code, CodeMirror, tree-sitter, LSP, Lattix, Sourcetrail, sigma.js.
