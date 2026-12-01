# Scale

The reference for how Sight stays fast. The decision is [0011](decisions/0011-viewport-cost.md).

## The one rule

No cost in the pipeline is proportional to the model. Every cost is proportional to what is on screen.

A model of twenty thousand nodes and a model of two hundred cost the same to look at, because looking at one costs the same in both.

## Why the earlier design failed

Five stages were O(model), and each was a wall on its own:

| Stage | The mistake | The cost |
|---|---|---|
| Parse | one TOML file per node, eagerly | a hundred thousand file reads |
| Model | structs with `String` fields | memory and clones grow with the model |
| Transport | the whole model as JSON over IPC | serialisation on every load |
| Layout | ELK over the whole graph | superlinear, on the wrong thread |
| Render | one DOM element per node | the browser's layout engine in the hot path |

The symptom looked like "the view is too big." The disease was that the pipeline had no notion of a viewport.

## Pipeline

```text
bundle/            .sight/ TOML and Markdown
  │  parse, incremental
  ▼
index.bin          mmap'd, columnar, derived
  │  query: scope + level + viewport + selector
  ▼
slice              binary typed arrays + string table
  │  layout: visible subtree only, cached by structure hash
  ▼
scene              positions, shapes, labels, edges
  │  render: instanced, culled, atlas labels
  ▼
frame
```

Each arrow crosses one boundary and carries one kind of thing. The model never crosses the last one.

## The index

```text
.sight/index.bin
  header     schema version, workspace hash, generation, counts
  nodes      fixed records: id, parent, kind, state, flags, name_off, story_off
  edges      fixed records: src, dst, kind
  strings    one arena of bytes, referenced by offset, never copied
  facets     kind / state / health / tag / anchor -> sorted u32 ranges
  levels     per level: node range, edge range, density, internal counts
```

A node is 32 bytes. Twenty thousand nodes is 640 KB. A hundred thousand is 3.2 MB, which mmaps in microseconds and never needs parsing again.

The index is derived, gitignored, and disposable. Deleting it costs one cold rebuild and nothing else. It is never hand-edited, so it can never disagree with the bundle.

## Incremental rebuild

An event names a node. That invalidates exactly:

- the node record,
- its outgoing and incoming edges,
- its ancestors' density and internal counts,
- the facet entries that mention it,
- the layout of its level, if its position changed.

Nothing else. This is the shape of a query graph with early cutoff: a change re-runs the dependent queries and stops where a result is unchanged. On twenty thousand nodes an edit touches tens of records.

## The slice

```text
get_slice(scope, level, viewport, selector, limit) -> Slice
```

```text
Slice
  ids        u32[n]
  parent     u32[n]
  pos        f32[n*2]      or empty, if the client lays out
  size       f32[n*2]
  kind       u8[n]
  state      u8[n]
  flags      u8[n]
  edges      u32[m*2]
  edge_kind  u8[m]
  strings    bytes[]       interned labels and titles, once
  total      u32           the count before the viewport, for the badge
```

Binary, not JSON. Control messages stay JSON because they are small; geometry and strings do not, because they are not.

`total` exists so the view can say "1,240 of 9,312" without the client ever holding 9,312.

## Layout

Layout runs in Rust, off the UI thread. It is the stage that Mermaid gets wrong, and the reason is instructive: Mermaid measures text and routes paths on the single-threaded DOM, so cost is superlinear in nodes. Its defaults — `maxTextSize` 50,000 characters, `maxEdges` 500 — are limits on the diagram *source*, which is why a large diagram fails to render at all rather than rendering badly. A native heuristic on the same input is reported at 14 ms against ~4,000 ms.

Sight lays out:

- one **level**, not the whole graph,
- the **visible subtree plus one ring**, not the whole level,
- seeded from the previous result, so positions are stable and an added node does not reshuffle,
- cached under a hash of the subtree's structure, so an unchanged subtree is never laid out twice.

## Rendering

| Drawn elements | Backend |
|---|---|
| ≤ 2,000 | SVG — selectable text, accessible, DOM events |
| > 2,000 | canvas — instanced quads, atlas labels, GPU picking |

Both read the same scene graph, so the switch is a constant, not a fork in the logic.

The canvas path follows the architecture sigma.js uses for tens of thousands of nodes: every node is a quad with a signed-distance-field shader, labels are glyphs from an SDF atlas, attributes live in data textures rather than DOM attributes, and picking reads a hidden framebuffer of id colours. No node is a DOM element.

Level of detail: rectangles with no labels below 0.5 zoom, container labels from 0.5, all labels above 1.0, and hover or focus always labels. Only the viewport plus a twenty percent margin is drawn.

## Three projections of the whole

Nothing refuses. The whole is always available, and the question is which projection answers it.

| Projection | Whole as | Rolls up | Legible because |
|---|---|---|---|
| `flow` | shape | by level | level 1 is always tens of boxes |
| `dsm` | structure | by level | a block matrix collapses |
| `outline` | index | by grouping | a list is a list |

### `dsm`

A hierarchical Dependency Structure Matrix. The same nodes on both axes, dependencies as cells, rolled up by level.

- Level 1 is a 12 × 12 matrix for Sight's own workspace: 144 cells, read at a glance, off-diagonal cells are the coupling.
- Clicking a cell expands the block one level down.
- At full detail it is never a grid. It is a sparse block matrix with a minimap, cells sorted by a clustering that pulls a clean system onto the diagonal.

A well-structured system leaves an empty triangle above the diagonal. A tangled one shows a cloud. No arrow diagram makes that statement as clearly, which is why DSM tools exist and why Lattix calls box-and-arrow diagrams "impossible" for large systems.

### `matrix` is not `dsm`

`matrix` answers a cross-cutting query — which modules read which keys — and it does not roll up, because rolling up "keys against modules" answers nothing. It keeps a selector and a limit. `dsm` is a topology, so it rolls up. Roll-up is the dividing line, not the word.

## Budgets

Targets until the scale experiment in [soundness](soundness.md) runs.

| Stage | 20,000 nodes | 100,000 nodes |
|---|---|---|
| Index build, cold | 3 s | 15 s |
| Index build, one node changed | 2 ms | 2 ms |
| Index open, warm | 10 ms | 30 ms |
| Viewport query | 5 ms | 15 ms |
| Layout, one level | 200 ms | 200 ms (level bounds it) |
| Layout, incremental | 15 ms | 15 ms |
| IPC slice | 2 ms | 2 ms |
| Frame | 16 ms | 16 ms |
| Cold open to first frame | 400 ms | 600 ms |

The rows that do not grow are the ones that matter. Layout is bounded by the level, not by the model, which is why it is flat.

## Failure modes, and what they look like

| Failure | Symptom | Guard |
|---|---|---|
| Model sent over IPC | first frame in seconds; memory spikes | the command returns a slice, and there is no command that returns the model |
| Layout on the DOM | frozen tab, superlinear | layout lives in Rust; the webview has no layout code |
| Layout of the whole level | a pause on every zoom | layout is viewport-bounded and cached |
| Full re-render on event | stutter per keystroke | events invalidate records, not frames |
| Silent truncation | "there are only 200" | `total` is always present |
| Refusal to draw | the tool is useless above 500 nodes | three projections, none of which refuse |

## Anti-patterns

- **Loading the model to count it.** `total` comes from the index.
- **Serialising the model to diff it.** Diff in Rust, send the changed ids.
- **Re-laying out to add one node.** Seed from the previous layout.
- **A DOM element per node.** Above two thousand, instance.
- **Justifying a limit with performance.** A performance limit moves when the renderer improves; a readability limit does not. Say which one you mean.
- **One projection.** A tool with only arrow diagrams must refuse or lie.
