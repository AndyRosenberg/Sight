# 0009 — Selection is part of the protocol

**Status:** accepted · 2026-11-30 · amended by [0010](0010-levels.md)

## Context

The views were specified for the size of a feature: twenty nodes, a dozen edges, one story per node. That is the right default, and it is not the whole problem.

A monorepo has fifty thousand files and a few hundred thousand symbols. A large domain has three hundred modules. A configuration surface has thousands of keys read in thousands of modules. The matrix view, as written in [0008](0008-runtime-surface.md), was "rows are keys, columns are modules" — at real scale that is fifteen million cells at 0.1% density. It is not a matrix. It is a spreadsheet nobody can read, rendered slowly.

The temptation is to add a search box and call it filtering. That fails three ways. Every view reimplements it, so they disagree. The CLI cannot answer the same question, so the agent and the app see different systems. And a search box filters what is *drawn*, not what is *loaded*, so the cost of a large model is still paid on every keystroke.

Filtering is not a widget. It is a resource.

## Decision

Four dimensions, one hard cap, one rule that forbids the unbounded case.

### 1. A selector is data, not a language

```toml
[filter]
scope  = "feature:000-base-editor"    # workspace | domain:<id> | feature:<id> | node:<id>
kinds  = ["flag", "config"]           # any node kind
state  = ["added", "changed"]         # added | changed | removed | unchanged
health = ["warning", "error"]         # ok | warning | error | stale
tags   = ["checkout"]                 # matches node.tags
anchor = ["broken", "planned"]        # resolved | broken | planned | missing
radius = 2                            # hops from the scope root; 0..3
text   = "retry"                      # id, title, summary, tags; never story bodies
limit  = 200                          # required above 500 candidates
```

Facets AND together. Values inside one facet OR together. That is the whole semantics: a conjunction of fixed vocabularies, one integer, one substring. There is no negation, no nesting, no parentheses, and no way to write a loop.

The protocol already refused an evaluator in [0005](0005-protocol-not-dsl.md). A selector does not reopen that question, because it has no expressions. It is a shape, and every field is enumerable from the schema.

### 2. Why not a query string

`kind:flag AND tag:checkout` is shorter and it is a mistake. It needs a parser in every client, which means five parsers that disagree on precedence. It invites `OR`, then `NOT`, then grouping, and the day it needs a function call the protocol has a language in it.

A compact serialization is fine as a *convenience* — `sight view matrix --select 'kinds=flag;tags=checkout'` — as long as the object stays normative and the string compiles to it. That is the same position as the authoring syntax in 0005: a front-end, not a fork.

### 3. Radius is the only graph operator

At three hundred nodes, "show me the domain" is unreadable. The question people actually ask is "show me what touches this." That is `radius`, and it is one integer.

- `radius = 0` — the scope node only.
- `radius = 1` — direct neighbours.
- `radius = 3` — capped, and the cap is not a preference. Breadth-first traversal on a hub with five hundred neighbours explodes; the traversal stops when it reaches `limit` results, so the cost is bounded by the output, not by the graph.

Radius is capped at three because four is a different question, and the answer to a different question is a different scope.

### 4. ~~No view is unbounded~~ — superseded

> **Amendment, same day.** This section was wrong, and the reason is worth keeping. It made a filter the price of seeing your own application, and it answered the scaling problem by refusing to answer it. A tool that cannot draw a five-hundred-node system is not an architecture tool, and a tool that makes you narrow before you have understood anything has the order backwards.
>
> Scale is handled by [level](0010-levels.md), not by selection. A selector answers a question; a level answers "how much". The whole application is always available, at a level where it is legible. Selection remains a protocol resource for the questions in sections 1, 2, 3, 5 and 6, and its scope is now optional.

A projection must declare its level. It may not declare nothing.

### 5. Truncation is reported, never silent

If the result hits `limit`, the response says so and carries the total. A view that quietly shows the first two hundred of nine thousand is worse than an error, because the human concludes there are two hundred.

```json
{ "v": 1, "total": 9312, "returned": 200, "truncated": true, "order": "state,kind,id" }
```

### 6. Order is part of the contract

Two clients must agree on what "the top twenty" means. The default order is `state` rank (added, changed, removed, unchanged), then `kind` rank (runtime and declared kinds first, because they are the ones that bite), then `id`. Deterministic, no ties, no locale dependence.

## Representations degrade, the model does not

One selector, three renderings, chosen by cardinality. The client picks; the data is identical.

| Result size | `matrix` renders | `flow` renders |
|---|---|---|
| ≤ 50 × 50 | a true grid | every node, hand-positioned |
| ≤ 500 | grouped rows: key, reader count, drill-down | clustered by domain, collapsed subgraphs |
| ≤ 5,000 | a ranked list with counts and one filter chip per facet | one node per domain, with counts |
| above | refuse, and name the facet that would narrow it | refuse, and name the scope that would narrow it |

The refusal is the important row. It is not a failure; it is the view telling you what it needs. "This would draw 9,312 keys. Narrow by domain or tag." That sentence is the difference between a tool for large codebases and a tool for demos.

## The model does not scale with the codebase

A fifty-thousand-file repository does not have fifty thousand nodes, and must not. A node exists because someone wrote an argument about it. If a repository has forty thousand nodes, the problem is not filtering — it is that nobody wrote forty thousand stories, and the map is a symbol dump wearing a story's clothes.

So the guard is a warning, not a limit: more than two hundred nodes in one domain map, or a node density above one per twenty lines of code, means the model is describing syntax rather than architecture.

## Performance budgets

| Operation | Budget | How |
|---|---|---|
| Facet lookup | O(1) per facet | Inverted index per facet, built once per load. |
| Radius traversal | bounded by `limit` | BFS that stops at `limit`, capped at 3 hops. |
| Text search | < 20 ms at 20,000 nodes | Prefix and trigram index over id, title, summary, tags. |
| Full selector | < 50 ms at 20,000 nodes | Intersect the smallest facet index first, then filter. |
| Incremental update | O(1) per event | Test the changed node against the selector; recompute radius membership only if it is in the boundary set. |

The last row is what makes live mode work on a large model. An event does not re-run the selector; it asks one membership question about one node.

## Consequences

- `selector` is a protocol resource, documented in [selection.md](../selection.md).
- `views/*.toml` gains an optional `[filter]` block; the default scope is the folder the view lives in.
- `get_view` takes a selector, and refuses an unbounded one.
- `sight view <type> --select <file>` renders a view headlessly, so the agent can be told "your scope is these twelve nodes" and can reproduce it.
- The snapshot gains facet indexes and a `total` per view.
- The brief's scope is a selector, which is what makes "bounded context" checkable rather than a promise.
- Every view test runs at three sizes: 30, 300, and 20,000 nodes.

## What would change this decision

If a real question needs negation — "everything except test modules" — the answer is a `scope` that excludes them by domain, not a `not` operator. If it needs a computed predicate, the answer is a new facet, defined in the schema, not an expression language. The moment a selector needs an evaluator, the protocol has become a programming language and this record has failed.

The amendment above already changed one thing: selection is no longer load-bearing for scale. If a future view needs a *computed* set rather than a filtered one, that is a level question first.
