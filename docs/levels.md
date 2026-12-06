# Levels

The whole application is always visible. A level decides how much of it you are looking at.

Each level is a complete description of the whole system, not a piece of it. Going deeper does not swap in a different picture; it adds detail to the same one. A reader who only ever opens level 1 has still been told everything the bundle says about how the system behaves — less finely, but without a hole. The app opens at level 1, which is the whole system, and the density budget warns when that whole is too dense to read rather than quietly choosing a different view.

The decision is [0010](decisions/0010-levels.md). This is the reference.

## Level

A level is the number of segments in a node id.

```text
editor.buffer        two segments   level 2
editor               one segment    level 1
ops.check            two segments   level 2
```

At level `L`, every node with at most `L` segments is drawn. A node with children at `L` stands for everything under it: the flow draws its children as the next step down rather than drawing a box around them.

Nothing is stored and nothing is configured. The level is a function of the tree, so it cannot disagree with the tree.

## Coarsening

An edge from `a` to `b` lifts to `(ancestor_L(a), ancestor_L(b))`.

- Parallel lifted edges merge into one, with `count` and the set of kinds present.
- An edge that lifts to a self-pair becomes an **internal count** on that container, not a loop.
- A container with forty internal edges is cohesive. A container with two is a folder.

Cost is one pass over the edges per level, computed once per load and cached.

## Density

```text
nodes          <= 300          how many boxes fit a screen at a readable size
edges          <= 1.5 * nodes  average degree 3: where arrows start to cross more than they connect
max degree     <= 12           one hub wired to everything is unreadable whatever the average
```

Starting values, calibrated by the scale experiment in [soundness](soundness.md), held as named constants. They describe when a node-link diagram stops communicating, which is well before the renderer stops rendering — and that distinction is the point. The budget is a claim about perception, not about speed. [Scale](scale.md) is what makes speed a non-issue.

The three numbers measure three different things: how much area is used, how much the average node is wired, and whether one node is a hub. A budget with two measures of the same quantity would be a contradiction — whichever bound is tighter silently deletes the other.

The default level is 1. It is not chosen by the budget. The budget can only ever say "this whole is dense", and there is no coarser level to escape to, because level 1 already is the whole. Making the budget choose the default would mean the app sometimes opens on a part and calls it the whole, which is the failure the level model exists to prevent. A repository with more than 300 domains has a naming problem, not a level problem, and the `outline` view is the complete projection for it.

A feature view is always at leaf level. A feature map is already a bounded set of leaves, so there is nothing to coarsen and no reason to.

## When the budget is exceeded

The view draws the level it was asked for and says so once:

> 12 domains, 19 edges, average degree 3.2. Dense. `outline` shows every node.

It never refuses, and it never silently drops nodes. The user always sees the whole system; the only thing that changes is whether the app suggests a projection that copes better. Coarsening is a gesture the user makes, not a decision the app makes for them.

## Layout

Children are laid out inside their parent's rectangle, using ELK's hierarchical layout. A container is a real box with a title bar.

Expanding a container relayouts that subtree, leaves the rest in place, and anchors the viewport on the node that was clicked. A full relayout on level change is fine inside the budget; incremental relayout of one subtree is a later optimisation.

Layouts are cached per `(scope, level, structure_hash)`, so moving between levels costs nothing after the first visit. Every position is computed from the map and the level; none is committed.

## Representations

| View | Answers | Cost |
|---|---|---|
| `flow` | What is the shape? | Layout, bounded by the density budget. |
| `dsm` | What depends on what? | A sparse block matrix, no layout. |
| `outline` | What exists, in what state? | One pass, no layout. |

`outline` groups by domain and lists each node with kind, state, health, and the first line of the summary. It is complete by construction, which makes it the honest whole-app view at five thousand nodes, and the fastest way to find something you cannot name.

Both views are whole. They differ in what they project.

## Level of detail

| Zoom | Drawn |
|---|---|
| below 0.5 | rectangles, no labels, fill by state |
| 0.5 to 1.0 | container labels |
| above 1.0 | all labels |
| hover or focus | always labelled |

Only the viewport plus a twenty percent margin is drawn. SVG below two thousand drawn elements, canvas above, from the same scene graph. The threshold is a constant in the view registry.

## Scale, split by view type

| View | Scale handled by | Why |
|---|---|---|
| `flow`, `dsm`, `outline` | level | Topology has a hierarchy, so it can be coarsened. |
| `matrix`, `timeline` | [selector](selection.md) | A cross-cutting query has no hierarchy to coarsen. |

A matrix of keys against modules is not a zoomed-out graph. Coarsening it yields a smaller matrix that answers nothing, so it keeps a scope and a limit.

## CLI

```bash
sight view flow --scope workspace --level 1 --json
sight view outline --scope workspace --json
sight view flow --scope domain:checkout --level 2 --json
sight levels --scope workspace --json    # density at each level, and the default
```

`sight levels` prints the measurement, so a disputed default is a number rather than an opinion:

```json
{ "v": 1, "scope": "workspace", "levels": [
  { "level": 1, "nodes": 12,  "edges": 9,   "degree": 1.5, "within_budget": true,  "default": true },
  { "level": 2, "nodes": 34,  "edges": 61,  "degree": 3.6, "within_budget": true },
  { "level": 3, "nodes": 34,  "edges": 61,  "degree": 3.6, "within_budget": true }
]}
```

## Anti-patterns

- **Refusing to draw.** "Narrow by domain" is not an answer to "show me my application." The three projections exist so there is always one that works.
- **Justifying the budget with performance.** A performance limit moves when the renderer improves, and then the tool says something different about your system for no reason.
- **Silently dropping nodes.** A view that hides a domain to fit the budget is a lie about the system.
- **Filtering as a substitute for a level.** A filter that hides a domain can make a broken system look healthy; a level cannot.
- **A grid for a sparse matrix.** That is a selection problem, not a level problem, and it is solved by scoping.
- **Committing child positions.** They are computed. Only a container's own position is authored.
- **A level per view file.** Level is a property of the projection, not of the folder.
