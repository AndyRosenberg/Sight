# 0011 — Cost is proportional to the viewport, not the model

**Status:** accepted · 2026-11-30 · amends [0010](0010-levels.md)

## Context

Two records so far answered scale badly. 0009 refused to draw. 0010 drew, but justified its density budget with performance — "coarsen because it is too slow" — which is a weak foundation, because a faster renderer would then change the answer, and because it means the tool's honesty depends on a benchmark.

Both were treating a symptom. The disease is in the load path, and it has five sites:

1. **Parse.** One TOML file per node, opened and parsed eagerly. A large model is a hundred thousand small file reads.
2. **Model.** Nodes held as structs with `String` fields. Memory grows with the model and every clone copies text.
3. **Transport.** The whole model is serialized as JSON and sent across the Tauri IPC boundary, on every load and every refetch.
4. **Layout.** ELK runs over the whole graph, not the part being looked at.
5. **Render.** One DOM element per node, so the browser's layout engine is in the hot path.

Five steps, each O(model). Any one of them alone is a wall. Together they are why a five-thousand-node model stutters, and none of them is about the *view* wanting to show everything.

So the goal is not "show everything cheaply." It is: **no cost in the pipeline is proportional to the model. Every cost is proportional to what is on screen.**

## Decision

### 1. The model never crosses the process boundary

The Rust side holds the model. The webview asks for a *slice*: a level, a viewport rectangle, a selector. It never receives the model, and there is no code path that sends it.

This is the single most important rule here, because it makes every later optimisation possible and it makes the failure mode impossible. A view cannot accidentally become O(model), because the data to do it never arrives.

Slices are binary where they are large: a typed array of `(id, x, y, w, h, kind, state, flags)` for geometry, and a separate interned string table for labels. JSON stays for control messages, which are small.

### 2. The index is a file, not a load step

Sourcetrail stores its graph in SQLite and answers queries on demand; rust-analyzer never materialises the whole graph, it computes queries through salsa with early cutoff. Both arrived at the same shape: **a persistent index, queried, not a model, loaded.**

So:

```text
.sight/index.bin      mmap'd, columnar, rebuilt incrementally
  header              schema version, workspace hash, generation
  nodes               fixed-size records, 32 bytes: id, parent, kind, state, flags, name_off, story_off
  edges               fixed-size records, 12 bytes: src, dst, kind
  strings             one arena, byte offsets, never copied
  facets              kind, state, health, tag, anchor -> sorted u32 ranges
  levels              per level: node range, edge range, density
```

Fixed-size records and an interned string arena mean a node is 32 bytes, not a struct with five `String`s. Twenty thousand nodes is 640 KB — smaller than one hero image, and it fits in L2. A hundred thousand is 3.2 MB and mmaps in microseconds.

The index is derived. It is never committed, never hand-edited, and deleting it costs one rebuild.

### 3. Rebuild is incremental, and bounded by the event

An event names a node. That invalidates: the node record, its edges, its ancestors' density, the facet entries that mention it, and the layout of its level if its position changed. Nothing else.

That is the same shape as salsa's query graph with early cutoff: a change re-runs the queries that depend on it and stops when a result is unchanged. On a twenty-thousand-node model an edit touches tens of records, not twenty thousand.

### 4. Layout is computed for a subtree, cached by content

Layout is the expensive stage — it is the one Mermaid gets wrong. Mermaid runs Dagre in the browser over the whole graph, on the single-threaded DOM, and the cost is superlinear; its default `maxTextSize` is 50,000 characters and `maxEdges` is 500, which is a limit on the *diagram source*, not the diagram. WebSequenceDiagrams replaced the same problem with a native layout heuristic and reports 14 ms where Mermaid takes ~4,000 ms, and says the reason plainly: measuring text and routing paths on the DOM is the bottleneck, not the graph.

So:

- Layout runs in Rust, off the UI thread, never on the DOM.
- It runs for a **level**, and within a level for **the visible subtree plus one ring**.
- Results are cached under a hash of the subtree's structure, so an unchanged subtree is never laid out twice.
- Positions are stable: adding a node does not reshuffle the graph, because layout is incremental and seeded from the previous result.

### 5. Rendering is instanced

Sigma.js renders tens of thousands of nodes smoothly, and the architecture is the answer: every node is a quad with a signed-distance-field shader, labels are glyphs from an SDF atlas, picking uses a hidden framebuffer of id colours, and attributes live in data textures rather than in DOM attributes. No node is a DOM element.

Sight uses the same shape. Below two thousand drawn elements, SVG — because text is selectable and the DOM is accessible and it is genuinely nicer. Above it, one canvas with instanced quads, an atlas for labels, and GPU picking. Same scene graph, two backends, one threshold constant.

### 6. The density budget is a readability limit, never a performance limit

This is the correction to 0010. The budget exists because a thousand edges on one screen communicates nothing — not because a thousand edges are slow. With the pipeline above, drawing them is cheap and the picture is still useless.

Keeping the two separate matters. If the budget were a performance limit, then a faster renderer would silently change what the tool says about your system, and the tool would be honest only up to a benchmark. As a readability limit, it is a claim about human perception, and it stays true however fast the machine gets.

## Three ways to see the whole, none of which refuses

The prior art is blunt about this. Lattix describes its hierarchical Dependency Structure Matrix as enabling "visualizations of large complex systems which would otherwise be impossible with box-and-arrow style diagrams." That is the whole argument in one sentence: **box-and-arrow is one projection, and it is the one that fails first.** A tool that has only that projection must either refuse or lie.

So the whole is always available, in three projections, and the user picks:

| Projection | Shows the whole as | Legible to |
|---|---|---|
| `flow` at level *L* | the shape, coarsened | any size, because level 1 is always tens of boxes |
| `dsm` at level *L* | the structure, as a hierarchical matrix | any size, because a block matrix rolls up |
| `outline` | the index, grouped and complete | any size, because a list is a list |

### The matrix, specifically

A Dependency Structure Matrix is complete: every module on both axes, every dependency as a cell. It is also O(n²) cells, which is why it is rendered hierarchically rather than as a grid.

At level 1, twelve domains is a 12 × 12 matrix — 144 cells, readable at a glance, off-diagonal cells are the coupling you care about. Click a cell and it expands into the block at level 2. At level 3 the matrix is never a grid: it is a block matrix with a minimap, sparse cells only, sorted by a clustering that puts a clean system on the diagonal. A well-structured system shows an empty upper triangle; a tangled one shows a cloud. That is a stronger statement than any arrow diagram can make, and it is why DSM tools exist.

The roll-up is the same operation as level coarsening, applied to a different projection. That is the unifying idea 0010 was missing: **level is a property of the projection, not of the graph.**

## Budgets

Targets, not measurements, until the experiment in [soundness.md](../soundness.md) runs.

| Stage | Budget at 20,000 nodes | How |
|---|---|---|
| Index build, cold | 3 s | Parallel parse, one file write. |
| Index build, one node changed | 2 ms | Incremental invalidation. |
| Index open, warm | 10 ms | mmap, no parse. |
| Viewport query | 5 ms | Range scan over a sorted level array. |
| Layout, one level | 200 ms | Rust, cached, seeded. |
| Layout, incremental | 15 ms | One subtree. |
| IPC slice | 2 ms | Binary typed arrays. |
| Frame | 16 ms | Instanced, culled, atlas labels. |
| Cold open to first frame | 400 ms | Index warm, level 1, layout cached. |

## Consequences

- `sight-core` owns the index, the level computation, layout, and slices. The webview owns pixels and interaction, nothing else.
- The snapshot API is replaced by `get_slice(scope, level, viewport, selector)`.
- `.sight/index.bin` is gitignored, derived, and disposable.
- `dsm` joins the view registry beside `matrix`; `matrix` stays for cross-cutting key-by-module questions.
- Every view test asserts a first frame under 400 ms at 20,000 nodes, on a laptop, with the index warm.
- The density budget moves to `docs/levels.md` as a readability constant with its own justification.

## What would change this decision

If the viewport query cannot be answered from a sorted level array in 5 ms at a hundred thousand nodes, the index gains a quadtree over positions, and nothing else changes. If instanced rendering cannot do text well enough at the low end, the SVG threshold moves up and the DOM path stays. If a projection turns out not to roll up — a timeline does not, a diff does not — then that projection keeps a selector, and the rule narrows to "every projection either rolls up or is scoped," which is still not a refusal.
