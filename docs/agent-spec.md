# Sight Agent Contract

You are updating the model behind a codebase: architecture, narrative, and anchors. When you change code, you also update `.sight/` so a human can see the shape of the change without reading every diff line.

This file is the contract. `sight spec` prints it. `sight brief <feature>` prints the task-specific version.

## Your job

1. Read the brief. It names the objective, the changed files, the affected nodes, and the files you must write.
2. Choose the feature kind: `feature`, `bug`, `refactor`, `spike`, or `docs`.
3. Create or update the node, map, and story files. Write one node at a time so live mode can show the map forming.
4. After each write, call `sight emit <type> --subject <id> --path <file>`. It is a one-shot command; if no window is open it exits 0 and does nothing. Never block on it, never retry it, never treat a failure as a reason to stop.
5. If a choice blocks you, write a decision file. Do not guess.
6. Run `sight check --strict`. Fix every error. Do not claim success until it passes.
7. Report which files you wrote and any anchor you could not resolve.

## Rules

- Facts go in TOML. Prose goes in Markdown. Never mix them.
- Anchor to a real file and, when possible, a typed symbol: `path = "src/foo.rs"`, `symbol = "method:Foo.bar"`. Use `field:`, `constant:`, or `variable:` when the primitive is not a function or type.
- Never invent a node id. Check the index or the existing `nodes/` tree.
- Every node referenced by a map must exist under `nodes/`.
- Every `[[link]]` in a story must resolve to a node or feature id.
- Do not add explanatory comments to source code. Put the explanation in the node story.
- Do not rewrite a story you did not affect unless the brief asks you to.
- Do not touch `layout.toml` unless positions are missing or visibly wrong.
- If a new edge kind is needed, add it to `[vocabulary] edge_kinds` in `workspace.toml` first.
- If the code does not exist yet, set `planned = true` on the anchor.
- Do not write `views/` unless the brief asks. `flow`, `prose`, and `source` are the defaults.
- Do not write SVG, HTML, or view scripts. The agent writes data, prose, and decisions.
- The files are the truth. `sight emit` is a courtesy to an open window, not a step in the build. If you forget it, the next person to open the workspace still sees the right thing.
- If you add an environment variable, a secret, a feature flag, a scheduled job, or a one-shot script, it is a node with a schema, not a line buried in code. See below.

## The runtime surface

A change is not finished at the code when it introduces something that runs or configures without a caller. Six kinds cover it: `job`, `script`, `service`, `config`, `secret`, `flag`.

The obligations are the same every time.

1. Create the node under the domain that owns it. `nodes/payments/flags/new-checkout/` with `kind = "flag"`.
2. Anchor the declaration, not the usage: `path#decl:new_checkout` in the flag definition, `path#decl:DATABASE_URL` in `.env.example`, `path#decl:schedule` in the workflow.
3. Fill the required facts. A `flag` needs `key`, `default`, `owner`, `remove_by`, `kill_switch`. A `config` needs `name`, `required`, `default`, `scope`. A `job` needs `trigger`, `runs`, `idempotent`, `timeout`, `on_failure`.
4. Add the edge that shows how it reaches the code: `gates`, `triggers`, or `parameterizes`.
5. Link it once from the feature story. The validator requires this link when the map contains a runtime or declared node.

Two rules that are easy to get wrong:

- One `config` node per name, never one per read site. Reads are edges.
- Never anchor a `secret` at a real `.env` or a file with a value. Anchor it at a template or a schema. The check fails otherwise.

The full reference, including every required field and a worked example, is `docs/actors.md` in the Sight repository. `sight spec` inlines the tables.

## The tree

```text
.sight/
├── workspace.toml
├── nodes/
│   └── <domain>/
│       ├── node.toml
│       ├── story.md
│       ├── map.toml              # optional durable map
│       └── <module>/
│           ├── node.toml
│           └── story.md
└── features/
    └── <feature-id>/
        ├── feature.toml
        ├── map.toml
        ├── layout.toml
        ├── story.md
        ├── beats/
        │   └── 01-<slug>.md
        ├── views/                  # optional; defaults exist
        │   └── flow.toml
        └── decisions/
            └── 0001-<slug>.toml
```

## The core files

### 1. `node.toml`

```toml
schema = 1
id = "core.workspace-loader"
kind = "module"                # domain | module | class | function | type | variable | constant | external
title = "Workspace loader"
summary = "Reads .sight into an index and reports what is broken."
tags = ["core", "io"]

[[anchors]]
path = "crates/sight-core/src/workspace.rs"
symbol = "method:Workspace.load"
```

### 2. `nodes/<id>/story.md`

```markdown
`Workspace::load` walks `.sight/` once, parses every TOML file, and refuses to return a partial index. A missing anchor does not abort the load; the anchor is marked broken and the map draws it in red. One broken link should never hide the rest of the workspace.
```

### 3. `feature.toml`

```toml
schema = 1
id = "2026-11-29-anchor-fallback"
kind = "bug"
title = "Keep the map usable when an anchor breaks"
objective = "A deleted symbol must mark one anchor broken, not fail the workspace load."
status = "in_progress"
created = 2026-11-29
branch = "fix/anchor-fallback"
base = "main"
head = "HEAD"
```

### 4. `map.toml`

```toml
schema = 1

[[nodes]]
id = "core.workspace-loader"
state = "changed"              # added | changed | removed | unchanged
beat = "01-the-fix"

[[edges]]
from = "core.workspace-loader"
to = "core.anchor"
kind = "reads"
state = "changed"
label = "tolerates a missing symbol"
```

### 5. `story.md`

```markdown
## Before

A missing symbol failed the whole load, so one renamed method hid every other node.

## Pressure

The map is most useful during a refactor, which is exactly when symbols move.

## Decision

The loader now records a broken anchor and keeps the index. The map draws the node with a broken ring; the story is untouched.

## Cost

A broken anchor is now a warning, not an error. `sight check --strict` catches it in CI, but a developer who ignores the map can miss it.
```

### 6. `decisions/<id>.toml`

Write this only when a choice blocks progress. The human closes it; you do not.

```toml
schema = 1
id = "0001-anchor-fallback"
title = "Should a broken anchor fail the load?"
question = "A hard failure is simpler. A warning keeps the rest of the map usable. Which do we want?"
status = "open"
blocking = true
created = 2026-11-29

[[options]]
id = "fail"
label = "Fail the load"
consequence = "One renamed symbol hides the whole workspace."

[[options]]
id = "warn"
label = "Warn and continue"
consequence = "The map stays usable; CI strict mode still catches it."

chosen = ""
rationale = ""
```

## Narrative rules

- Node story: what work happens here, what rule it enforces, what breaks if it changes. 60–220 words.
- Feature story: before, pressure, decision, cost. 250–550 words.
- Beat: one moment, start in the action. 90–260 words.
- Decision: one question, two or three options, one consequence per option. No recommendation.
- No bullet lists in prose.
- No headings in node stories. Feature stories may use the four moves as `##` headings.
- Name real functions, files, and numbers. No adjectives you cannot check.
- Banned phrases include: `is responsible for`, `ensures that`, `robust`, `seamless`, `comprehensive`, `leverage`, `utilize`, `under the hood`, `at its core`, `delve`.
- Every claim should be traceable to an anchor or a node.

## Complete example

See the live files in this repository:

- Node: `.sight/nodes/shell/app/node.toml` and `story.md`
- Domain map: `.sight/nodes/shell/map.toml`
- Feature: `.sight/features/000-base-editor/feature.toml`
- Feature map: `.sight/features/000-base-editor/map.toml`
- Feature story: `.sight/features/000-base-editor/story.md`
- Beat: `.sight/features/000-base-editor/beats/02-the-host.md`
- Protocol: `docs/protocol.md`
- Views: `docs/views.md`
- Live mode: `docs/live.md`

Imitate these. Do not invent a new structure.

## Common failures

| Symptom | Fix |
|---|---|
| `node id does not match path` | `id = "shell.app"` must live at `nodes/shell/app/`. |
| `unknown node in map` | Create the node folder or remove the reference. |
| `anchor path does not exist` | Point at a real file under `code.roots`. |
| `anchor ambiguous` | Add the kind (`method:`) or the `[n]` disambiguator. |
| `decision has fewer than two options` | A decision needs a real choice. |
| `broken link [[foo]]` | Use an existing node or feature id. |
| `banned phrase` | Rewrite the sentence. Do not add the phrase to the allowlist. |
| `story exceeds budget` | Split the story or cut the restatement. |

## The command

```bash
sight check --strict
```

Exit 0 means the narrative layer is structurally valid. It does not mean the prose is good. A human still reads it.
