# File Format

## Principles

- **A folder is a subject; a file is a concern.** A feature folder holds metadata, map, and story as separate files. A node folder holds facts and narrative separately.
- **Data is TOML. Prose is Markdown.** Never mix them with frontmatter.
- **The tree is the index.** No registry file, no database. The loader walks `.sight/` and builds the index in memory.
- **IDs are stable and path-shaped.** A node id `core.workspace-loader` lives at `nodes/core/workspace-loader/`.
- **Anchors are the only link to code.** Identity is `path#kind:Symbol`. Line ranges are advisory.

## The concerns

| Concern | File | Answers |
|---|---|---|
| Mapping | `node.toml` anchors, `feature.toml` refs | Where does this live in code? |
| Feature | `feature.toml` | What change are we looking at? |
| Diagram | `map.toml` | What is connected, and which way does it flow? |
| View | `views/*.toml` | Which projection is open? |
| Decision | `decisions/*.toml` | What choice is open, and why? |
| Narrative | `story.md`, `beats/*.md` | Why is it shaped this way? |

## Tree

```text
.sight/
├── workspace.toml
├── nodes/
│   └── core/
│       ├── map.toml            # optional: durable domain map
│       ├── edges/              # optional: one story per named edge
│       │   └── index-reads-model.md
│       └── workspace-loader/
│           ├── node.toml
│           └── story.md
├── sessions/
│   └── 001-navigation/
│       ├── session.toml
│       ├── story.md
│       └── beats/
└── features/
    └── bootstrap/
        ├── feature.toml
        ├── map.toml
        ├── story.md
        ├── beats/
        │   ├── 01-the-problem.md
        │   └── 02-the-loader.md
        ├── views/
        │   └── flow.toml
        └── decisions/
            └── 0001-flow-direction.toml
```

A node folder may be nested arbitrarily deep. Its id is the dot-joined path under `nodes/`, with hyphens preserved.

## `workspace.toml`

```toml
schema = 1
name = "Sight"

[code]
roots = ["crates", "src", "src-tauri"]
ignore = ["target", "node_modules", "dist", ".sight"]

[narrative]
max_words_node = 250
max_words_beat = 300
max_words_feature = 600

[coverage]
min = 0.90

[vocabulary]
edge_kinds = ["owns", "calls", "triggers", "gates", "parameterizes"]
ignored_env = ["CI", "HOME"]   # names the env-var coverage check skips

[walk]
entry = "web.flow"             # the user's action: where a story begins
root = "workspace.folder"      # the atom everything is made of
```

- `schema` is required and gates migrations.
- `code.roots` bounds anchor resolution and coverage scans.
- `narrative` budgets are hard caps enforced by `sight check`.
- `vocabulary.edge_kinds` is the allowlist for every map. `vocabulary.ignored_env` lists environment variables the coverage check does not require a `config` node for.
- A key this version does not read is a warning, not a silent no-op (`workspace.unknown_key`).
- `walk` names two places to start reading, and both are node ids. `entry` is the action a person takes — the click, the request, the keystroke — and `root` is the atomic thing everything else is built from, such as the table or the folder. A flow read top-down starts at `entry` and follows the arrows to the result; read bottom-up it starts at `root` and follows them the other way. A walk that names a node the bundle does not have is an error (`walk.unknown`), because a start the map cannot draw is a button that rearranges the picture around nothing.

### Two repositories, one map

A feature that spans a Rails backend and a Next.js frontend is one map, and the bundle belongs to the folder that holds both:

```text
app/
├── .sight/            # one bundle for the pair
├── backend/           # rails
└── frontend/          # next
```

`code.roots` lists both folders, and every anchor starts with its repository folder: `backend/app/models/user.rb`, `frontend/components/checkout.tsx`. The app opens the parent, so both resolve, and the map can show the request crossing from one to the other. Anchors that climb out with `../` are an error, because the window it was given cannot open them.

## `node.toml`

```toml
schema = 1
id = "core.workspace-loader"
kind = "module"
title = "Workspace loader"
summary = "Reads .sight into an index and reports what is broken."
tags = ["core", "io"]

[[anchors]]
path = "crates/sight-core/src/workspace.rs"
symbol = "Workspace::load"
lines = [42, 118]
```

- `kind`: `domain`, `module`, `class`, `function`, `type`, `variable`, `constant`, `field`, `job`, `script`, `service`, `config`, `secret`, or `flag`. See [the runtime surface](actors.md) for the six non-code kinds.
- `summary`: one factual sentence. The narrative belongs in `story.md`.
- `anchors`: at least one for every kind except `domain`. A domain is a grouping, not an artifact, so its evidence is its children and its `map.toml`; pointing it at one file would claim the domain is that file. A domain may still carry anchors when it also names a document. A `service` may anchor at the config that names it instead of at a client module. Anchors never leave the workspace: an anchor is a promise that clicking it opens something, and the window cannot open a file outside the folder it was given.
- `symbol` is preferred. Without it, the anchor is file-level.
- `symbol` may be a plain name or a typed selector: `path#kind:Symbol`. Canonical examples: `src/models/user.rb#method:User.save`, `src/models/user.rb#field:User.email`, `src/models/user.rb#constant:User.MAX_LOGIN_ATTEMPTS`.
- `kind` in the anchor is one of `class`, `function`, `method`, `type`, `variable`, `constant`, `field`, `module`, `decl`. Without it, the resolver returns the best match and reports ambiguity if there are several.
- `decl:` names a key declared inside a file rather than a symbol: `path#decl:DATABASE_URL`. It is the anchor for `config`, `secret`, `flag`, and for the schedule block of a `job`. Each format has one rule for finding the key; an unknown format returns `unsupported`, never a guess.
- `Workspace::load` is accepted and normalized to `method:Workspace.load`. New anchors should use the typed form.
- Local variables are allowed but unstable. Prefer fields, constants, and globals for durable nodes.
- `lines` is a hint for the code viewer; it is never used for identity.
- `planned = true` marks an anchor whose code does not exist yet. A missing planned anchor is info, not an error. Remove the flag when the file lands.

A variable or constant is a node when the change depends on it:

```toml
schema = 1
id = "domain.user.max-attempts"
kind = "constant"
title = "Maximum login attempts"
summary = "Caps failed logins before a lockout."
tags = ["auth", "limit"]

[[anchors]]
path = "src/models/user.rb"
symbol = "constant:User.MAX_LOGIN_ATTEMPTS"
```

The story for a variable explains the invariant, the unit, or the reason for the value. It does not restate the literal.

A node's story is `story.md` beside it:

```text
nodes/core/workspace-loader/story.md
```

## `feature.toml`

```toml
schema = 1
id = "bootstrap"
kind = "feature"              # feature | bug | refactor | spike | docs
title = "Bootstrap the format and validator"
objective = "Make .sight load, validate, and fail with useful diagnostics."
status = "in_progress"        # draft | in_progress | review | merged | archived
created = 2026-11-29
branch = "sight/bootstrap"
base = "main"
head = "HEAD"

[[anchors]]
path = "crates/sight-core/src/workspace.rs"
```

- `kind` is chosen by the agent. A bug is not a second-class feature; it has the same map and story obligations.
- `objective` is one sentence. The full arc belongs in `story.md`.
- `base` and `head` are git refs used for diff and coverage. They may be omitted for a design-only feature.
- Feature-level anchors cover files that are part of the change but do not belong to a node.
- A feature may carry its own `[walk]`, and it wins over the workspace's, because a feature is a smaller story with a smaller start. Same two keys, same rule about ids.

## `walk` in a feature

```toml
[walk]
entry = "editor.buffer"
```

The keys mean what they mean in `workspace.toml`. A feature that names no walk inherits the workspace's.

## `map.toml`

The semantic graph. It references nodes by id; it never defines them.

```toml
schema = 1

[[nodes]]
id = "core.workspace-loader"
state = "changed"             # added | changed | removed | unchanged
beat = "02-the-loader"

[[nodes]]
id = "core.schema"
state = "unchanged"

[[edges]]
from = "core.workspace-loader"
to = "core.schema"
kind = "reads"
state = "changed"
label = "validates on load"
```

- Every referenced node must exist under `nodes/`.
- `state` describes the feature's relationship to the node or edge, not the node's permanent state.
- `beat` optionally points at a file stem under `beats/`.
- `label` is a short edge caption, at most 80 characters. Longer explanation belongs in the edge story.
- Default edge kinds: `owns`, `calls`, `reads`, `writes`, `emits`, `listens`, `depends_on`, `implements`, `renders`, `guards`. A workspace may extend the list.

### Edge attributes

An edge carries three optional facts besides its label and its story:

```toml
[[edges]]
from = "api.flows"
to = "notify.mail"
kind = "emits"
label = "the mail about a flow"
when = "When the transaction committed"
cardinality = "many"
optional = true
```

- `when` is the condition under which the arrow applies. It is an attribute of the edge, never a node: a condition has no independent identity, and drawing it as a box would double the node count to say something a caption already says.
- `when` must be a sentence a person would say, opening with `When`, `If`, `Unless`, `Once`, or `While`, and it must name something: at least three words. `edge.when_voice` refuses the rest. "The team matches" is not a condition, it is a fragment; "When the flow belongs to a team you are in" is.
- `when` is a caption read on the arrow, so it fits in twelve words. The rest of the reasoning is the edge story's job.
- `cardinality` is `one` or `many` and describes the target side of the arrow. `optional` says the arrow may be absent, and it requires `cardinality` because "maybe one" and "maybe many" are different claims.
- A merged edge — several arrows collapsed into one line between two boxes — carries none of the attributes of the edges it replaced. There is no honest way to say which of nine conditions survived, so it says nothing and the reader drills in.

## Edge stories

An edge is a claim — "this calls that" — and a claim with no reason behind it is the weakest thing on the map. An edge may name itself, and the name resolves to a Markdown file beside the map that declared it.

```toml
[[edges]]
from = "core.index"
to = "core.model"
kind = "reads"
label = "flattens the model into columns"
id = "index-reads-model"
```

```text
nodes/core/edges/index-reads-model.md
```

- Every edge may carry a story, not only the conditional ones. An edge is the "between" place on a map, and the reason two things are joined is usually more interesting than either end. A condition without a story is a caption nobody explained.
- `id` is a file stem, not a path: it resolves inside `edges/` next to the map that declared the edge. Nothing to get wrong.
- A named edge with no file is an error (`edge.no_story`). A file with no edge is a warning (`edge.orphan`) — it reads as documentation about a connection that no longer exists.
- Edge prose gets the same rules as node prose at a smaller budget (120 words): no headings, no bullets, the claim in the first sentence, every `[[link]]` resolving.
- Edges are asked for one at a time over the API, not carried on every slice. A slice is drawn once; an edge is read once.

### What decides a condition

A condition is not a thing of its own, so its evidence is not a file of its own either: it is the branch that chooses this arrow, and that branch is a few lines inside the code at one of the ends. An edge names it the way a node names its home.

```toml
[[edges]]
from = "api.flows"
to = "notify.mail"
kind = "emits"
when = "When the transaction committed"
id = "mail-after-commit"
label = "the mail about a flow"

[[edges.anchors]]
path = "src/api/flows.rs"
symbol = "function:commit_flow"
```

- An edge anchor is optional, and most edges have none: "this calls that" usually has no branch of its own. Write one when the reader of the condition would ask *where* — a `when` with an anchor opens the code at the line that tests it.
- Point at the function that holds the test, not at the whole module and not at the other end in general. The anchor's job is to answer "where is this decided", and a file is a place, not an answer.
- The same rules as a node anchor, because the same code checks them: the path must exist and stay inside the workspace (`anchor.path`, `anchor.outside`), the symbol must be in the file (`anchor.symbol`), and a `planned` anchor that has since been written warns (`anchor.built`).
- An edge anchor never changes the drawing. A condition is still a caption on an arrow; the anchor is what the caption opens.

## Sessions

A session is a bounded episode of work, usually one conversation with an agent. It exists to answer two questions a diff cannot: what did this work change, and how did we get here.

```text
.sight/sessions/001-navigation-and-the-matrix/
├── session.toml
├── story.md
└── beats/
    └── 01-the-breadcrumbs-were-two-questions.md
```

```toml
schema = 1
id = "001-navigation-and-the-matrix"
title = "Navigation and the matrix"
status = "active"            # active | closed
actor = "claude-code"
base = "8a45ce2"             # the commit the session started from
feature = "000-base-editor"  # optional
started_unix = 1780000000
```

- `started_unix` is when the session began. The app reads the day off it and nothing else; a hand-written bundle may write `started = "2026-12-03"` instead.
- `base` is the whole scoping mechanism. What the session changed is `git diff <base>`; there is no bookkeeping to fall out of step, and no watcher.
- At most one session may be `active`. "What is this change part of" has one answer (`session.multiple_active`).
- A closed session with no `story.md` is a warning (`session.no_story`), because a session with no story is a branch name.
- A session story is the one narrative that may use headings: what changed, why it went that way, what is left. It explains a sequence rather than a state.
- Beats are the moments where the work changed direction. They are optional; a session that timestamps every step is a log, not a story.
- `sight session start <title>`, `end`, `show`, `diff`. The base commit is read from git at the moment of starting, because a session that guesses where it began cannot answer what it changed.

## Domain maps

A domain node may own a durable map of its children at `nodes/<domain>/map.toml`. It uses the same schema as a feature map, minus `state` and `beat`.

```toml
schema = 1

[[nodes]]
id = "shell.app"

[[nodes]]
id = "shell.windows"

[[edges]]
from = "shell.app"
to = "shell.windows"
kind = "owns"
```

- The feature map is the **change lens**. The domain map is the **durable lens**.
- A domain map may reference any node, but a node outside the domain is a warning: it is probably an edge, not a member.
- Domain maps make the architecture navigable without a feature open.

## Positions

There is no layout file. Where a box goes is computed from the map every time: a
row is one hop further along the flow, the boxes in a row are ordered by what
points at them, and a band between two rows is as tall as the wires that cross
it. A hand-written position is a second opinion about the same picture, and two
opinions drift.

## `views/`

A view is an optional projection of the feature or node. v1 ships `flow` (visual), `prose` (narrative), `walkthrough` (narrative), and `source` (code). A feature declares a walkthrough through `views/walkthrough.toml`; when present, it is the feature's default narrative reading. `prose` is the fallback when no walkthrough is declared.

```toml
schema = 1
id = "flow"
layer = "visual"          # visual | narrative | code
type = "flow"             # registered view type
title = "Flow"
source = "map.toml"
options = { direction = "top_down", group_by = "domain" }
```

- `id` is unique within the feature or node.
- `source` must exist and be compatible with the type. It is relative to the folder that contains `views/`.
- An unknown `type` is a warning and falls back to the default for its layer.
- `options.direction` is `top_down` or `bottom_up` and decides which end of the story a flow view opens from. A reader who names a direction in the request overrides it.
- A walkthrough declares `layer = "narrative"`, `type = "walkthrough"`, and `source = "map.toml"`. Its order comes from the map's `[[nodes]]` list; beats and anchors stay in their existing files. It is the default feature narrative when declared, not an additional source of truth.
- See [views](views.md) for the visual and narrative types.

## `decisions/`

A decision is a file the agent opens and the human closes.

```toml
schema = 1
id = "0001-flow-direction"
title = "Which direction should the flow run?"
question = "Left-to-right reads like a pipeline. Top-to-bottom reads like a hierarchy. Which fits this map?"
status = "open"              # open | decided | rejected
blocking = true
created = 2026-11-29

[[options]]
id = "lr"
label = "Left to right"
consequence = "Reads as a pipeline; wider than tall."

[[options]]
id = "tb"
label = "Top to bottom"
consequence = "Reads as a hierarchy; taller than wide."

chosen = ""
rationale = ""
```

- The agent writes `question`, `options`, and `consequence`.
- The human writes `chosen`, `rationale`, `status`, and `decided`.
- A blocking decision is visible on the affected node in the visual layer.
- Decisions are durable. They stay in the feature folder after merge.
- See [live mode](live.md) for the event that opens and closes them.

## Stories and beats

- `story.md` on a node: the durable story of that node.
- `story.md` on a feature: the arc of the change.
- `edges/<id>.md`: why two nodes are joined, at most 120 words.
- `story.md` on a session: how this episode of work got from `base` to here. The only narrative with headings.
- `beats/*.md`: optional close-ups in the feature walkthrough. Pure prose, ordered by filename. A map node points at a beat with `beat = "<file stem>"`.

Inline links use `[[node.id]]` or `[[feature.id]]` and are validated. They are the only markup beyond ordinary Markdown.

## Validation

Errors fail `sight check`. Warnings fail only with `--strict` (used in CI).

**Errors**
- Missing or unknown `schema`.
- Duplicate node or feature id.
- Node id does not match its folder path.
- Anchor path missing (unless `planned = true`).
- Anchor path leaves the workspace (`anchor.outside`). The app refuses to open it, so a bundle that anchors at `../other-repo/x.rb` is green here and blank in the window. Put `.sight/` in the folder that contains both repositories and start each anchor with its repository folder.
- A node has no `story.md` (`node.story`). Every node needs one, domains included: a box a reader can click has to say something.
- Map references an unknown node.
- Unknown edge kind.
- Unknown feature `kind`.
- Unknown anchor `kind`.
- A `job`, `script`, `service`, `config`, `secret`, or `flag` node is missing a required fact.
- A `secret` node anchors at a file that is not a template or a schema.
- A feature adds a runtime or declared node and its story does not link it.
- Unknown decision `status`.
- Layout references a node absent from the map.
- Broken `[[link]]`.
- Story exceeds its hard word budget.
- Story contains a banned phrase.
- A story opens with a formula that could open any other document (`prose.buries`).
- A named edge has no `edges/<id>.md` (`edge.no_story`).
- More than one session is `active` (`session.multiple_active`).
- `[walk]` names a node the bundle does not have (`walk.unknown`).

**Warnings**
- No symbol of that name in the anchor's file (`anchor.symbol`). Best effort, by the same rule the code pane uses to find the line; `planned = true` silences it, and so does `decl:`, whose rule belongs to the format.
- A `when` with no story behind it (`edge.when_no_story`). Name the edge with `id` and write `edges/<id>.md`.
- A top-level key in `workspace.toml` that this version does not read (`workspace.unknown_key`). A setting that silently did nothing.
- Orphan node: not reachable from any feature or domain map.
- Domain map contains a node outside that domain. Edges may cross domains; nodes may not.
- Feature has no `objective` while status is `in_progress` or later.
- Feature has no story while status is `review` or later.
- Feature has a blocking decision still open while status is `review` or later.
- View `type` is unknown; the default for its layer is used.
- Decision has fewer than two options.
- Decision is `decided` without `chosen`.
- Changed file has no anchor in the feature (coverage).
- Story is stale: last commit touching the anchor is newer than the last commit touching the story.
- Em-dash density or a paragraph over 120 words.
- A changed file reads an env var with no `config` node (unless the name is in `[vocabulary] ignored_env`).
- A `flag` `remove_by` is in the past.
- A `script` with `run_once = true` ran more than 90 days ago.
- A `job` has no `on_failure`.
- A story's first sentence restates its own summary (`prose.restates`).
- `edges/<id>.md` exists and no edge declares `id` (`edge.orphan`).
- A session has no `base` commit (`session.no_base`).
- A closed session has no story (`session.no_story`).

## Coverage

For a feature with `base` and `head`, `sight check --coverage` runs:

```text
git diff --name-status base...head
```

A changed file is covered if any node in the feature map anchors it, or if it appears in `feature.toml` anchors. Uncovered files are warnings. The ratio is checked against `coverage.min`.

Coverage is the honest measure of whether the narrative describes the change.

## Versioning

`schema = 1` everywhere. A future migration is a separate command (`sight migrate`) that rewrites files in place and is reviewed like code. The app refuses to write a newer schema than it understands.

## Anchor kinds

The kind in an anchor is language-neutral, and the list is closed: `class`, `function`, `method`, `type`, `variable`, `constant`, `field`, `module`, `decl`. A Rust `struct` is a `type`, a Rust `fn` is a `function`, a Ruby `def` inside a class is a `method`. The kind describes what the reader is being pointed at, not how the language spells it.

`decl` is the escape hatch for a language whose construct has no neutral name, and it is also what a runtime anchor uses. It is not a synonym for "I did not want to decide": a node that uses `decl` for something that is plainly a function is a node that will not survive the first refactor.
