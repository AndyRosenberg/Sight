# Sight Agent Contract

You are updating the model behind a codebase: architecture, narrative, and anchors. When you change code, you also update `.sight/` so a human can see the shape of the change without reading every diff line.

This file is the contract. `sight spec` prints it. `sight brief <feature>` prints the task-specific version.

## Your job

1. Read the brief. It names the objective, the changed files, the affected nodes, and the files you must write.
2. Choose the feature kind: `feature`, `bug`, `refactor`, `spike`, or `docs`.
3. Create or update the node, map, and story files. Write one node at a time so live mode can show the map forming.
4. After a write, `sight emit <type> --subject <id> [--path <file>]` tells an open window that something changed. It is one shot, it exits 0 when no window listens, and it changes nothing on disk. Never block on it, never retry it, never treat a failure as a reason to stop, and never let it decide what you do next: the files are the truth and the event is a doorbell.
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
- If a new edge kind is needed, add it to `[vocabulary] edge_kinds` in `workspace.toml` first.
- If the code does not exist yet, set `planned = true` on the anchor.
- Do not write `views/` unless the brief asks. `flow`, `prose`, and `source` are the defaults. A walkthrough is opt-in: declare `views/walkthrough.toml` with `layer = "narrative"`, `type = "walkthrough"`, and `source = "map.toml"`. Order its nodes in `map.toml`, attach beats with `beat = "<file stem>"`, and use existing node anchors. After a walkthrough write, emit `walkthrough.updated --subject feature:<feature-id> --path <changed-file>`. The event asks the open window to refetch and open that feature's declared walkthrough; it never carries the walkthrough itself. If the feature has no declared walkthrough, the window leaves the reader where they are. To open a feature directly from a terminal, run `sight app <repo> --feature <feature-id>`; a declared walkthrough is its default reading, and prose remains the fallback.
- Do not write SVG, HTML, or view scripts. The agent writes data, prose, and decisions.
- Name the walk. `[walk] entry` in `workspace.toml` is the action a person takes — the click, the request, the keystroke — and `[walk] root` is the atomic thing everything else is made of, such as the table or the folder. Two ids, both real nodes. The flow is a flowchart: read top-down it starts at `entry` and follows the arrows through what that needs, and read bottom-up it starts at `root` and follows the same arrows the other way. Nothing is drawn inside anything. A bundle with no walk still draws; it starts wherever the arrows do.
- The files are the truth. Live mode is a courtesy to an open window, not a step in the build. If the app never hears about a write, the next person to open the workspace still sees the right thing.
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
│       ├── edges/                # one story per named edge
│       │   └── <edge-id>.md
│       └── <module>/
│           ├── node.toml
│           └── story.md
├── sessions/
│   └── <NNN-slug>/
│       ├── session.toml
│       ├── story.md
│       └── beats/
└── features/
    └── <feature-id>/
        ├── feature.toml
        ├── map.toml
        ├── story.md
        ├── beats/
        │   └── 01-<slug>.md
        ├── views/                  # optional; defaults exist
        │   ├── flow.toml
        │   └── walkthrough.toml      # opt-in guided reading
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
id = "loader-reads-anchor"
```

An edge may name itself with `id`. The name is a file stem: the prose goes in `edges/<id>.md` beside the map that declared it. Name an edge when the reason for the arrow is not obvious from its label, which is most arrows. A named edge with no file is an error.

The `[[nodes]]` list is also the cast of the story: the reader lights these and dims the rest of the system, and the order they appear in is the order the beats walk through them. Name the parts your story is actually made of. A feature that names three nodes out of sixty dims most of the screen, which is a true statement about the feature and a bad one about the reading.

An edge may also carry the condition it applies under:

```toml
[[edges]]
from = "api.flows"
to = "notify.mail"
kind = "emits"
label = "the mail about a flow"
id = "mail-after"
when = "When the transaction committed"
cardinality = "many"
optional = true
```

`when` is written the way a person says it, opening with `When`, `If`, `Unless`, `Once`, or `While`, and it names the thing it is about. The checker refuses anything else, because "the team matches" is a fragment and leaves the reader asking what matches. Twelve words at most: it is read on the arrow.

A condition is never a node. It has no independent identity, and a box for it would double the count to say what a caption already says.

`cardinality` is `one` or `many` for the target side. `optional` means the arrow may be absent, and it needs `cardinality`. When several edges collapse into one line between two boxes, the merged edge carries none of their attributes — there is no honest way to pick which of nine conditions survived.

A condition has no identity of its own, so its evidence is the code that decides it. Point the edge at the function that holds the test:

```toml
[[edges.anchors]]
path = "src/api/flows.rs"
symbol = "function:commit_flow"
```

Write one when the reader of the condition would ask where. Point at the function that tests it, not at the module and not at the other end in general. An edge anchor is held to the same rules a node's anchor is: the path must exist inside the workspace and the symbol must be in the file. It changes nothing about the drawing; it is where the caption opens.

### 4b. `edges/<id>.md`

Why these two are joined, in 120 words or fewer. No headings, no bullets. Every edge may have one; a `when` with no story behind it is a caption nobody explained.

Write in the active voice and name the actor. "The notifier queues the mail after we commit" tells a reader who does what; "the mail is queued after the transaction commits" hides both actors and says less in more words. The checker flags the second.

```markdown
The loader reads an anchor before it has a symbol, because the map has to be
drawable while a rename is in flight. The read is a lookup by path and kind,
not a parse: the symbol table is a later pass, and the loader must not depend
on it or a broken parser would empty the map.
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

### 7. `sessions/<NNN-slug>/`

Start a session when you begin a piece of work, not when you finish it. It is the answer to "what is this change part of" and "how did we get here".

```toml
schema = 1
id = "001-anchor-fallback"
title = "Anchor fallback"
status = "active"              # active | closed
actor = "claude-code"
base = "8a45ce2"               # the commit you started from
feature = "000-base-editor"    # optional
```

`sight session start "Anchor fallback"` writes this folder and reads `base` from git for you. Use it; do not type the hash.

What the session changed is `git diff <base>`. Nothing else records it, so nothing can be wrong.

`sessions/<dir>/story.md` is the one narrative that may use headings:

```markdown
## What changed

## Why it went that way

## What is left
```

Write it before you close the session. A closed session with no story is a warning, because a session without a story is a branch name.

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
- Do not open with a formula. "This module…", "The purpose of this file is…", "This component is responsible for…" — the checker calls these `prose.buries` and they are errors, because a sentence that could open any other file has told the reader nothing. Open with the claim.
- Do not restate the summary. The summary is already on screen above your story; a first sentence that repeats it spends the one line the reader is guaranteed to read. The checker compares the two and warns above 60% word overlap.

## Complete example

`examples/ledger/` is a small Python program with a bundle that passes `sight check` with no errors and no warnings. It is five nodes, two domains, one feature, one edge story, and a walk, and it is short enough to read in one sitting. Start there. The rest of these pointers are the larger bundle this repository uses on itself:

- Bundle: `examples/ledger/.sight/`
- Node with an anchor: `examples/ledger/.sight/nodes/ledger/store/node.toml`
- Feature with beats: `examples/ledger/.sight/features/000-totals-by-currency/`
- Edge with a condition: `examples/ledger/.sight/nodes/ledger/map.toml` and `edges/asks-for-a-total.md`

The files in this repository, for a bundle with more shapes in it:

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

## Every rule, by code

`sight check` puts a code on every complaint. This table is the whole list. A test in `crates/sight-core/tests/rules.rs` reads the checker's own source and fails when the checker grows a code that is missing here, or when a row names a code the checker never emits, so the table cannot drift from the code in either direction.

`error` fails the build. `warning` passes `sight check` and fails `sight check --strict`, which is what CI runs.

| Code | Level | The rule |
|---|---|---|
| `anchor.built` | warning | The anchor says `planned = true` and the file exists. Drop the flag. |
| `anchor.kind` | error | The kind before the colon is not one of `class`, `function`, `method`, `type`, `variable`, `constant`, `field`, `module`, `decl`. |
| `anchor.missing` | error | A node with no `[[anchors]]` entry. Every node points at the code that makes it true. An edge anchor is optional, so this never fires for one. |
| `anchor.outside` | error | The path resolves outside `code.roots`, so the window cannot open it. Open Sight on a folder that contains both. |
| `anchor.path` | error | The path does not exist under `code.roots`. Checked for a node's anchor and for an edge's. |
| `anchor.symbol` | warning | The file exists and the symbol is not in it. Rename the symbol, anchor the line, or set `planned = true`. |
| `bundle.parse` | error | A file did not parse. The message carries the parser's line and column. |
| `decision.chosen` | error | A closed decision names no `chosen` option. |
| `decision.id` | error | `id` does not match the file name. |
| `decision.options` | warning | Fewer than two options. A decision with one option is a note. |
| `decision.status` | error | `status` is not `open` or `closed`. |
| `docs.link` | error | A relative Markdown link points at a file that does not exist. |
| `edge.bad_cardinality` | error | `cardinality` is not `one` or `many`. |
| `edge.empty_when` | error | `when = ""`. Drop the key or say the condition. |
| `edge.long_when` | error | `when` runs past twelve words. It is read on the arrow. |
| `edge.no_story` | error | An edge named with `id` has no `edges/<id>.md`. |
| `edge.optional_without_cardinality` | error | `optional` with no `cardinality`. `0..1` needs the `1`. |
| `edge.orphan` | warning | An `edges/<id>.md` file that no edge in the same folder declares. |
| `edge.when_no_story` | warning | An edge carries a `when` and no story behind it. Name the edge and write `edges/<id>.md`. |
| `edge.when_voice` | error | `when` does not open with When, If, Unless, Once, or While, or it names no actor. Write the sentence a person would say. |
| `fact.missing` | error | A runtime node is missing a fact its kind requires. See the tables in `docs/actors.md`. |
| `feature.id` | error | `id` does not match the folder name. |
| `feature.map.beat` | error | The map names a beat with no `beats/<n>-<slug>.md`. |
| `feature.map.edge` | error | An edge end is not in the map's `[[nodes]]` list. |
| `feature.map.edge.kind` | error | An edge kind that is not in `[vocabulary] edge_kinds`. |
| `feature.map.unknown` | error | The map names a node that does not exist. |
| `feature.objective` | error | `objective` is empty. One sentence, the thing the work achieves. |
| `feature.story` | error | The feature has no `story.md`. |
| `feature.story.unlinked` | error | A runtime or declared node in the map is not linked once from the feature story. |
| `feature.untold` | warning | `--closure` only: a changed file that no node anchors. |
| `job.runs` | error | `job.runs` names something that is not a node. |
| `map.edge.floating` | error | An edge on a domain map touches no node in that map. |
| `map.edge.kind` | error | An edge kind that is not in `[vocabulary] edge_kinds`. |
| `map.edge.unknown` | error | An edge end is not a known node. |
| `map.outside` | warning | A domain map names a node that lives in another domain. |
| `map.unknown` | error | A map names a node that does not exist. |
| `node.duplicate` | error | Two folders claim the same id. |
| `node.id` | error | `id` does not match the folder path. `shell.app` lives at `nodes/shell/app/`. |
| `node.story` | error | The node has no `story.md`. |
| `node.title` | error | `title` is empty. |
| `prose.banned` | error | A banned phrase. Rewrite the sentence; do not add it to the allowlist. |
| `prose.budget` | error | The story runs past its word budget. |
| `prose.bullets` | error | A bullet list in prose. A story is sentences. |
| `prose.buries` | error | The story opens with a formula that could open any other file. Open with the claim. |
| `prose.heading` | error | A heading in a node story. Feature and session stories may use headings. |
| `prose.link` | error | `[[target]]` names no node or feature. |
| `prose.passive` | error | Passive voice. An error when `by` names the actor, a warning when the actor is missing. Put the actor in front of the verb. |
| `prose.restates` | warning | The first sentence repeats the summary word for word. Start after it. |
| `secret.anchor` | error | A secret anchored at a file that holds a value. Anchor the template or the schema. |
| `session.multiple_active` | error | More than one session is `active`. Close all but one. |
| `session.no_base` | warning | The session records no `base` commit. `sight session start` reads it from git. |
| `session.no_story` | warning | A closed session with no `story.md`. A session without a story is a branch name. |
| `view.layer` | error | A view `layer` outside the set `docs/views.md` lists. |
| `view.source` | error | A view names a source file that does not exist. |
| `view.type` | warning | An unknown view type. The view falls back to `flow`. |
| `walk.unknown` | error | `[walk]` names a node that does not exist. A walk starts at a place the map draws. |
| `workspace.unknown_key` | warning | A top-level key this version does not read. |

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
