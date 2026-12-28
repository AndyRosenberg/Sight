# Views

The model is written once. The views are projections of it.

Sight has three layers, and each layer can have more than one view type:

| Layer | v1 view | Later views |
|---|---|---|
| Visual | `flow` | `timeline`, `matrix`, then diff, swimlane, tree |
| Narrative | `prose`, `walkthrough` | decisions, compare, faq |
| Code | `source` | diff, blame, references |

A view never owns facts. It reads the same nodes, maps, stories, and anchors. Adding a view type changes the lens, not the model.

## The topology decides the view

A view is not a preference. Each question has a shape, and a projection that does not match the shape produces a hairball.

| Question | Shape | View |
|---|---|---|
| What connects to what? | graph | `flow` |
| What triggers what, and what sits outside? | graph, three bands | `flow` |
| Which modules read this key? | grid | `matrix` |
| When do things run, and what overlaps? | schedule | `timeline` |

`flow` draws three bands, derived from node kind: `job` and `script` above, code in the middle, `service` below. Band is a function of kind, so there is nothing to configure and nothing to keep in sync.

`config`, `secret`, and `flag` are cross-cutting. Drawn as boxes they collect every read site as an edge and stop being readable. They appear as a badge on the nodes they affect, and their own view is a `matrix`: rows are keys, columns are modules, a cell is a read site.

`timeline` places `job` nodes on a clock, with duration and overlap. It is the only honest way to show a schedule.

See [the runtime surface](actors.md) for the kinds these views project.

## Why this matters

The top level is visual. You open a feature and see its shape before you read a sentence. The flowchart is the first visual view, not the only one.

The narrative layer is also a view layer. A feature can be read as a story, a decision log, or a guided walkthrough. The prose is the source; the other views arrange it for a different question.

The code layer is the final zoom. It shows the anchored symbol, and it is editable.

## Drill-down

The default window opens on the visual layer. A feature opens its `flow` view; a node opens its `prose` view.

1. **Visual.** See the shape, the changed nodes, and the open decisions.
2. **Narrative.** Click a node. Read why it exists and what it costs.
3. **Code.** Click an anchor. Open the symbol, editable.

The breadcrumb keeps the path: `000-base-editor / editor.buffer / Buffer#save`. Back returns one layer, not one page. A node can open in its own window without losing the map.

In live mode, the open view updates as the agent writes. A new node fades in; a changed edge pulses once; a decision badge appears on the node it blocks.

### The address bar

The URL is the subject, so every place in the app has one, and a link is a place:

```text
?level=3&scope=core&node=core.check&view=flow&pane=story&direction=bottom_up&edge=core.check|ops.check|triggers&session=002-the-download&feature=001-let-them-in
```

`direction` is `top_down` or `bottom_up` and says which end of the story the flow is read from. `from` is a node id, and it starts the story there instead of wherever the bundle's walk or the arrows put it. `level` and `scope` say how deep and where. `node` is what is selected, `edge` is `from|to|kind` when the subject is a connection. `pane` says which of the three readings is open, and `session` says which session the session pane is showing — only while that pane is open, because the pane you are not reading is not part of where you are. `feature` is the story being read. A feature is a reading of the same code, so flipping to another one is a navigation: the address bar records it, the back button returns to the reading you left, and the map lights the parts that story is about while the rest of the system stays on screen at a lower weight.

With no `feature` the map is the whole system, with every box lit and no change marked. A change only exists relative to a story, so nothing claims to be added or removed until a reader picks one.

Back and forward are the browser's, and nothing keeps a second stack that could disagree with the bar.

## The view contract

A view is an optional TOML file beside the thing it projects:

```text
features/000-base-editor/
├── feature.toml
├── map.toml
├── story.md
├── beats/
└── views/
    ├── flow.toml
    └── decisions.toml
```

```toml
schema = 1
id = "flow"
layer = "visual"          # visual | narrative | code
type = "flow"             # registered view type
title = "Flow"
source = "map.toml"       # the resource this view projects
options = { direction = "top_down", group_by = "domain", level = "auto" }
```

- `id` is unique within the feature or node.
- `layer` and `type` are validated against the view registry.
- `source` must exist and be compatible with the type. It is relative to the folder that contains `views/`.
- `options` is type-specific and validated by the type.
- `level` is `auto` or an integer. `auto` picks the coarsest level inside the density budget. See [levels](levels.md).
- `filter` is an optional selector, for views that ask a cross-cutting question rather than project a topology. See [selection](selection.md).
- A missing view file means the default for that layer.
- An unknown type is a warning and falls back to the default; it is not a broken workspace.

There is one default view per layer and no second projection of the same
layer. A feature may declare a walkthrough as its narrative default; prose
remains the fallback and an explicit pane link can still choose prose. A view
that showed the same nodes as a tree of folders would be a second opinion about
one picture, and the reader would have to know which opinion to trust.

## Visual views

### `flow` (v1)

A directed graph of the feature or domain. Nodes are modules, classes, functions, types, variables, and externals. Edges are calls, reads, writes, ownership, and the rest of the vocabulary.

A flow is a story with a shape, not a scatter of boxes. It is a flowchart:
rows are steps, an arrow is a relation, and nothing is drawn inside anything. A
box's row is how far along the story it sits, counted in hops from the start,
and a row is ordered by what points at it so the arrows stay short. Depth is
importance, so a reader who looks at nothing but the rows still reads the story.

The same tree reads in two directions, and the direction is a parameter of the request, never a switch:

```bash
sight view flow                          # top-down: what a person meets first
sight view flow --direction bottom_up     # the other end: what the system is made of
sight view flow --from web.flow           # start the story at a node
sight view flow --direction bottom_up --from workspace.folder
```

**Top-down** starts at what a person experiences — the click, the request, the keystroke — and follows the arrows toward the end result. **Bottom-up** starts at the work itself and follows the same arrows the other way. Neither is more true. They are the same system read from opposite ends, and which one a reader wants is a fact about the reader, so it belongs in the address and not in the chrome.

The start is chosen in this order: an explicit `from`, then the walk's `entry` for top-down and its `root` for bottom-up, then the graph's own ends, and finally the busiest node if the flow is a loop.

Nothing is dropped. A box the flow cannot reach is drawn apart from the story and dimmed, and a pan finds it.

Every arrow carries the relation it stands for, written on the line: "calls",
"feeds", "opens". Every box carries a sentence on what it does there, in the
words its author used, because a box that says only its own name makes the
reader open it to find out what it is for. A condition is a gate on one line,
so it is a bead where the line leaves its box and a sentence sitting on that
line; a line with a condition is dashed. A band between two rows is as tall as
the wires that cross it, and a stage wider than the pane is split into lines
that sit close together, because they are one stage.

See [0020](decisions/0020-the-flow-is-a-flowchart.md).

Visual grammar:

- Shape by kind: domain as a rounded container, module as a rectangle, class as a card, function as a pill, type as a hexagon, variable as a small tag, service as a dashed rectangle, job and script as a flag-ended bar.
- Band by kind: `job` and `script` above, code in the middle, `service` below. Band is a function of kind, so it needs no configuration.
- Fill by state: added green, changed amber, removed red, unchanged neutral.
- Edge style by kind: `calls` solid, `reads` dotted, `writes` dashed, `owns` thick, `depends_on` gray, `guards` double, `triggers` bold with an arrowhead, `gates` dotted with a diamond, `parameterizes` thin gray.
- Badges: beat number, coverage dot, open decision, broken anchor, config or flag read.
- Zoom: feature → domain → node → symbol. Focus plus context, never the whole graph.

At scale the graph coarsens rather than the model changing. Above the density budget the view draws the next level up, keeps every domain on screen, and says which level it is showing. It never refuses and never silently drops a node. See [levels](levels.md).

### `outline` (v1)

A complete grouped list: domain, then node, with kind, state, health, and the first line of the summary. No layout, one pass over the model, and complete by construction.

It is the whole-application view that survives five thousand nodes, and the fastest way to find something you cannot name. The outline is also the fallback when a flow cannot be laid out inside its budget, so a view never fails to open.

Clicking a node opens the narrative view for that node. Clicking an anchor opens the code view at the symbol. The visual layer is the entry point, not a poster.

### `dsm` (v1)

A Dependency Structure Matrix. The same nodes on both axes, dependencies as cells, bands by domain. Complete, and never an arrow hairball.

Level 1 is a small square — fifteen domains, 225 cells — where the off-diagonal cells are the coupling. At level 2 it is a sparse block matrix. Rows are ordered by domain and then by id, never by degree: a matrix that reorders itself to look tidy cannot be compared with yesterday's.

Direction is the reading. A filled cell below the diagonal means the row depends on a row that comes earlier, which is the ordinary case; a filled cell above it means a dependency on something that comes later, which is where a cycle would be. The diagonal is drawn, because a node that depends on itself is a fact about the system rather than a rendering artifact.

It exists because box-and-arrow is one projection and it is the one that fails first on large systems. A clean system leaves an empty triangle; a tangled one shows a cloud. See [scale](scale.md).

### `matrix` and `timeline`

`matrix` plots two facets against each other: keys against modules for configuration, nodes against features for coverage. It does not roll up, because rolling up "keys against modules" answers nothing, so it keeps a selector and a limit. It is a grid below fifty rows and grouped rows above, because a sparse matrix is mostly empty and a wall of empty cells answers nothing.

`timeline` places `job` nodes on a clock with duration and overlap, and in live mode places the agent's writes in order. A schedule is not a graph.

### Later visual views

- `timeline` — the order in which the agent touched the system. Useful in live mode.
- `matrix` — dependency or coverage matrix. Useful for finding coupling.
- `diff` — the change as a graph, with before and after edges.
- `swimlane` — request or data flow across domains.
- `tree` — ownership and containment when the graph is too dense.

Each one is a registered type with a schema for its options. None of them require a new file format.

## Narrative views

### `prose` (v1)

The feature story and the node story, plus beats. This is the fallback narrative view when a feature does not declare a walkthrough. It is Markdown, anchored by links to nodes and symbols.

### `walkthrough` (v1)

An opt-in narrative view declared by `views/walkthrough.toml`:

```toml
schema = 1
id = "walkthrough"
layer = "narrative"
type = "walkthrough"
title = "Read the change"
source = "map.toml"
```

The path is a projection of `map.toml`: nodes stay in map order, and a beat
appears once at the first node that names it. Nodes without a beat remain in
the path as code stops; the app does not invent prose for them. The current
step is the selected node, so the map, URL, and reading pane stay in sync.
Full node stories and connection details are read through the existing detail
APIs when the reader opens them. Selecting a feature with this declaration
opens the walkthrough by default. A feature-only URL such as
`?feature=001-let-them-in` does the same; an explicit `pane=story` or
`pane=code` link still wins. Without this declaration, `prose` remains the
default narrative view and no walkthrough is offered.

### Later narrative views

- `decisions` — the decision log: question, options, choice, rationale, status.
- `compare` — before and after, side by side, anchored to the same symbols.
- `faq` — the questions a reviewer actually asks, each answered by a link to a story.

These views arrange existing prose and decisions. They do not generate new claims. If a view needs a sentence that does not exist, the sentence belongs in the story first.

## Code views

`source` is the editable file at an anchor. `diff` and `references` come later. The code view is the only layer that writes source; the visual and narrative views write only `.sight` files.

## View registry

The registry is data, not code branches:

```ts
type ViewType = {
  id: string;
  layer: "visual" | "narrative" | "code";
  source: "map" | "story" | "feature" | "file";
  needsLayout: boolean;
  interactive: boolean;
};
```

The app ships `flow`, `prose`, `walkthrough`, and `source`. `walkthrough` is
opt-in to declare, and is the default feature narrative when declared; prose
is the fallback. Any editor that implements the protocol can ship the same
views and add its own.

## Rules

- The visual layer is the default entry point for a feature.
- A view is deterministic. The same files produce the same picture.
- The agent writes graph data, prose, and decisions. It never writes SVG, HTML, or view scripts.
- A view may hide detail, but it may not invent it.
- Adding a view type is a protocol change, not a fork of the format.
