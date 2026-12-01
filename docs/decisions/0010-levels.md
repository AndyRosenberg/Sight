# 0010 — Levels: the whole application is always visible

**Status:** accepted · 2026-11-30 · amends [0009](0009-selection.md) · amended by [0011](0011-viewport-cost.md)

## Context

[0009](0009-selection.md) answered the scaling problem with a refusal: no view may be unbounded, so a workspace-wide picture requires a facet that narrows it. That rule is wrong, and the objection that killed it is simple. A small application *should* open as one picture. A large one should open as one picture too, at the zoom where a picture still means something. Making the user narrow before they have understood anything has the order backwards, and a tool that cannot draw five hundred nodes is not an architecture tool.

The real question is not "how do we avoid drawing everything." It is **what is everything, at this zoom.**

## Decision

The model has a hierarchy. Draw it.

### 1. Level is derived from the id

A node id is a path. `checkout.route` has two segments. `checkout` has one. So:

| Level | Shows | Sight's own workspace |
|---|---|---|
| 1 | every node with one segment, as a container | 12 domains |
| 2 | every node with two segments | 34 nodes |
| 3 | three segments | — |

A node with children at the current level is drawn as a container. A node without children is drawn as itself. Nothing is configured, nothing is stored, and nothing can disagree with the tree.

### 2. Edges lift to the level

An edge between two leaves lifts to the edge between their ancestors at the current level. Parallel lifted edges merge into one, carrying `count` and the set of kinds.

An edge whose ends lift to the same container becomes an **internal count** on that container, not a self-loop. That number is useful: a box with forty internal edges is cohesive, and a box with two is a label on a folder.

This is graph coarsening, and it is cheap: one pass over the edges per level, computed once per load and cached. Twenty thousand edges is a millisecond.

### 3. Density chooses the default level

> **Amendment, same day.** This section justified the budget with performance, and that was the wrong ground. [0011](0011-viewport-cost.md) makes the pipeline cost proportional to the viewport, so drawing a thousand edges is cheap. The budget survives because a thousand edges on one screen communicates nothing, which is a claim about perception and stays true however fast the machine gets. A readability limit does not move when the renderer improves; a performance limit does, and a tool whose honesty depends on a benchmark is not honest.

Legibility is not a matter of taste, it is a ratio. A node-link diagram is readable while the drawn graph stays inside a budget:

```text
nodes        <= 300
edges        <= 1.5 * nodes
max degree   <= 12
```

These are starting values, calibrated by the experiment in [soundness.md](../soundness.md), not laws of nature. They live as named constants so the calibration changes one place.

> **Amendment, 2026-11-30, after the first implementation.** This section first read `average degree <= 6`, next to `edges <= 1.5 * nodes`. Those two are the same quantity: `edges <= 1.5n` *is* average degree 3, so the looser bound could never fire and one of the three numbers was dead. The third measure is now max degree, which is a different thing — a single hub wired to everything is unreadable whatever the average says, and a hub is also a design smell worth naming.

> **Amendment, same day.** The default level is 1, and the budget does not choose it. The original rule was "the coarsest level inside the budget", which sounds prudent and is wrong in both directions. For a small workspace it opened on level 2, hiding the twelve domains that are the whole system. For a large one it had nothing to coarsen to, because level 1 already is the whole. A rule that either shows a part and calls it the whole, or does nothing at all, is not a rule. Level 1 is the default because the whole system is the default; the budget only ever produces a sentence saying the whole is dense and naming `outline` as the projection that copes.

### 4. Exceeding the budget coarsens, it does not refuse

If a level is too dense, the view draws it anyway and says so once, in the corner: *"12 domains, 19 edges, average degree 3.2. Dense. `outline` shows every node."*

That sentence is the whole difference between a tool for large systems and a tool for demos. The picture is always there. The user is told what they are looking at and given one key that copes better. The app never moves the camera on its own: a view that silently changes resolution is a view whose coordinates stop meaning anything.

### 5. Compound layout, one subtree at a time

Children are laid out inside their parent's box. ELK supports hierarchical layout, so a container is a real rectangle with a title bar and its children inside it.

Expanding a container relayouts that subtree and leaves the rest where it was, then anchors the viewport on the node that was clicked. A full relayout on level change is acceptable at the sizes the budget allows; incremental relayout of one subtree is the later optimisation, not the v1 requirement.

The layout is cached per level, keyed by `(scope, level, layout_hash)`. Switching levels back and forth is free after the first visit.

### 6. Three representations of "the whole"

A picture is not the only way to see everything, and for a large system it is not the best one.

| View | Answers | Cost |
|---|---|---|
| `flow` | What is the shape? | Layout, bounded by the density budget. |
| `dsm` | What depends on what? | A sparse block matrix, no layout. |
| `outline` | What exists, and in what state? | One pass, no layout. |

`outline` is a complete grouped list: domain, then node, with kind, state, health, and the first line of the summary. It is the honest answer to "show me everything" when everything is five thousand nodes, because that is how humans read a large system anyway — a file tree, an API index, a table of contents.

`dsm` is a hierarchical Dependency Structure Matrix: the same nodes on both axes, dependencies as cells, rolled up by level. It is complete, it never becomes an arrow hairball, and it makes the statement a graph cannot — a clean system leaves an empty triangle above the diagonal. Lattix describes its own version as enabling "visualizations of large complex systems which would otherwise be impossible with box-and-arrow style diagrams," which is the honest framing: the arrow diagram is one projection and it is the one that fails first.

All three are whole. None is filtered. They differ in what they project, not in what they include.

### 7. Level of detail, and the renderer switch

- Below 0.5 zoom: rectangles, no labels, fill by state.
- 0.5 to 1.0: labels on containers only.
- Above 1.0: all labels.
- Hover and focus always show a label, whatever the zoom.
- Only the viewport plus a twenty percent margin is drawn.

SVG below two thousand drawn elements, because it keeps text selectable and accessible. Canvas above it, from the same scene graph. The threshold is a constant, not a policy.

### 8. Scale is handled by level for topology, and by selection for queries

This is the clean split that 0009 was missing.

| View | Scale handled by | Why |
|---|---|---|
| `flow`, `dsm`, `outline` | level | Topology has a hierarchy, so it can be coarsened. |
| `matrix`, `timeline` | selector | A cross-cutting query has no natural hierarchy to coarsen. |

A configuration matrix is not a zoomed-out graph; it is a different question. Coarsening it produces a smaller matrix that answers nothing. So the configuration matrix keeps a scope, and the topology projections keep a level. Both are always available; neither refuses.

The distinction is now sharper than it was here: `dsm` rolls up because it is a topology, and `matrix` does not because it is a query. Roll-up is what separates them, not the word "matrix".

## Why a level is not a filter

| | Filter | Level |
|---|---|---|
| Removes | nodes you did not ask for | detail, uniformly |
| Chosen by | the user's question | the legibility budget |
| Can hide a whole domain | yes | never |
| Answers | "which ones" | "how much" |

Confusing them is what produced the refusal rule. A filter that hides a domain can make a system look healthy when it is not. A level cannot: it always shows every domain, and only ever hides the contents of a box.

## Consequences

- `flow` and `outline` gain a `level` option; it defaults from the density budget.
- The snapshot carries per-level coarsened graphs, or the edges to build them.
- `layout.toml` positions a level; a container's position is its own, and children are laid out inside it.
- `docs/levels.md` is the reference.
- The check warns when one level is far outside the budget and no coarser level exists, because that means the domain itself is too wide to read.
- Every view test runs at 30, 300, and 5,000 nodes, and asserts that a picture is produced at each size.

## What would change this decision

If the density budget turns out to be wrong by a factor of three in either direction, the constants move and nothing else does. If a projection cannot be coarsened at all — a timeline, a diff — it keeps a selector and the rule narrows to "every projection either rolls up or is scoped," which is still not a refusal. If compound layout proves too slow to expand interactively at a thousand nodes, the answer is to expand into a separate window at the next level rather than to give up the level. If a real system is genuinely flat — two thousand nodes in one domain, no hierarchy — then the model is the problem, not the view, and the check should say so.
