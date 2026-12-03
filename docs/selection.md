# Selection

A selector answers a question about the model. It is a resource, not a search box.

This document is the reference. The decision behind it is [0009](decisions/0009-selection.md), amended by [0010](decisions/0010-levels.md).

## What selection is not

Selection does not exist to make large systems viewable. That is [level](levels.md), and a level always shows the whole system.

The two mechanisms are easy to confuse and must not be. A level removes detail uniformly and can never hide a domain. A selector removes whatever does not match, and can hide anything. So a level is the default lens on topology, and a selector is how you ask a question: which flags are past their removal date, which modules touch the retry policy, what did this change touch.

The rule that survives from 0009 is narrower than the one it replaced: **a selector that returns the entire model is a mistake in the view file, and the check says so.** Not because the whole model is unviewable, but because a selector that selects everything is doing a level's job badly.

## The selector

```toml
[filter]
scope  = "feature:000-base-editor"
kinds  = ["flag", "config"]
state  = ["added", "changed"]
health = ["warning", "error"]
tags   = ["checkout"]
anchor = ["broken", "planned"]
radius = 2
text   = "retry"
limit  = 200
order  = "state,kind,id"
```

| Field | Values | Default |
|---|---|---|
| `scope` | `workspace`, `domain:<id>`, `feature:<id>`, `node:<id>` | the folder the view lives in |
| `kinds` | any node kind | all |
| `state` | `added`, `changed`, `removed`, `unchanged` | all |
| `health` | `ok`, `warning`, `error`, `stale` | all |
| `tags` | any tag in `node.tags` | all |
| `anchor` | `resolved`, `broken`, `planned`, `missing` | all |
| `radius` | `0`–`3` | the whole scope |
| `text` | substring over id, title, summary, tags | none |
| `limit` | positive integer | `200`, or `5000` for a matrix |
| `order` | comma list of `state`, `kind`, `id`, `readers`, `changed` | `state,kind,id` |

Facets AND together; values inside a facet OR together. There is no negation, no nesting, and no expression.

## Scope

A scope is a subject, using the same grammar as a window:

| Scope | Means |
|---|---|
| `workspace` | every node. Requires a facet, or the view is doing a level's job. |
| `domain:<id>` | the nodes in that domain map. |
| `feature:<id>` | the nodes in that feature's map. |
| `node:<id>` | one node, and its neighbours if `radius` is set. |

The scope is the only thing that can be large. Facets only ever shrink it, which is why they intersect cheaply: the smallest facet index is read first and the rest are membership tests.

## Radius

`radius` is the only graph operator, and the only thing that makes a three-hundred-node domain readable.

- `0` — the scope node alone.
- `1` — direct neighbours.
- `2` — neighbours of neighbours.
- `3` — the cap.

The traversal is breadth-first and stops when it has `limit` results, so its cost is bounded by the output rather than by the branching factor. A hub with five hundred neighbours does not cost 125 million steps at radius 3; it costs `limit` steps.

Radius composes with facets: `scope = "node:editor.buffer", radius = 2, kinds = ["flag", "config"]` answers "which flags and keys touch the buffer, directly or one hop out."

## Truncation

If the result reaches `limit`, the response says so.

```json
{
  "v": 1,
  "scope": "feature:000-base-editor",
  "total": 9312,
  "returned": 200,
  "truncated": true,
  "order": "state,kind,id"
}
```

A view that shows the first two hundred of nine thousand and says nothing is worse than an error, because the human concludes there are two hundred. The client renders the total and the facet that would narrow it.

## Order

Two clients must agree on what "the top twenty" means, so order is part of the contract.

`state` ranks added before changed before removed before unchanged, because a change is the reason you opened the view. `kind` ranks `job`, `flag`, `secret`, `config`, `script`, `service` ahead of code kinds, because the runtime surface is the part a diff hides. `id` breaks ties so the order is total and reproducible.

## Representations degrade, the model does not

One selector, several renderings. The client picks by cardinality; the data is identical.

| Result size | `matrix` | `flow` |
|---|---|---|
| ≤ 50 × 50 | true grid | every node, positioned |
| ≤ 500 | grouped rows with counts | clustered by domain, collapsed subgraphs |
| ≤ 5,000 | ranked list, one chip per facet | coarsen by level |
| above | ranked list of the top `limit`, with the total | coarsen by level |

A matrix has no level to coarsen to, so past the limit it shows the top rows and reports the total. A flow does have one, so it coarsens and says which level it is showing. Neither refuses to draw.

A configuration matrix is sparse — a few thousand non-empty cells in fifteen million. Below fifty rows it is a grid; above it, it is grouped rows sorted by reader count, because the question changes from "what is the shape" to "what is used most."

## Indexes

Built once per load, held in memory beside the model.

| Index | Shape | Used by |
|---|---|---|
| kind | kind → node ids | `kinds` |
| tag | tag → node ids | `tags` |
| state | state → node ids | `state` |
| health | health → node ids | `health` |
| anchor | status → node ids | `anchor` |
| adjacency | id → edge ends | `radius` |
| text | prefix and trigram → ids | `text` |

The text index covers id, title, summary, and tags. It does not cover story bodies; full-text search over prose is a separate index with a separate budget, because a story is a thousand words and a summary is ten.

## CLI

```bash
sight view flow --select .sight/features/000-base-editor/views/flow.toml --json
sight view matrix --scope feature:000-base-editor --kinds config,secret,flag --json
sight select --scope domain:checkout --radius 2 --kinds flag --json
```

`--select` takes a view file. Flags are a convenience that compile to the same object; the object is normative. A selector that would return the whole model exits 2 with a message naming the facet to add.

`sight select` is what the brief will use to bound its own context, once selectors land. "Your scope is these twelve nodes" is a selector, so it is reproducible by the agent and checkable by the check.

## Incremental updates

An event does not re-run the selector. The reader asks one membership question about one node, which is O(1). If the node is in the boundary set of a radius, the boundary is recomputed for that node only. This is why live mode costs the same on a twenty-node feature and a twenty-thousand-node workspace.

## Anti-patterns

- **A search box that filters the DOM.** Filters what is drawn, not what is loaded, so the model still costs full price and the CLI still disagrees.
- **`limit` as a silent cap.** Truncation must be reported with a total.
- **Alphabetical order.** The first screen of an alphabetical list of nine thousand keys is worthless.
- **A grid for a sparse matrix.** Fifteen million cells at 0.1% density is a wall of empty.
- **Using a selector to fit a large graph on a screen.** That is what a level is for, and a selector that hides a domain can make a broken system look healthy.
- **A `not` operator.** If you need "everything except tests," scope it to the domain that excludes them.
- **Modeling the codebase at symbol granularity.** If a repository has forty thousand nodes, nobody wrote forty thousand stories.
