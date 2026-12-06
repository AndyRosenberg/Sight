# 0012 — Layout is a tree, not a graph

**Status** superseded by [0020](0020-the-flow-is-a-flowchart.md). Accepted 2026-02-14, superseding the layout section of [0011](0011-viewport-cost.md), which said only that layout lives in Rust.

## Context

The first working flow view drew every node at a level as a sibling in a wrapped grid. At level 2 that put a domain's box next to its own children's boxes, so `editor` and `editor.buffer` sat side by side and nothing said which contained which. The picture was a list wearing a diagram's clothes.

A level is an id depth, so the nodes at a level already form a tree: `editor.buffer` is inside `editor` because of where its folder sits. Drawing them flat throws away the one structure the format guarantees.

## Decision

A node with drawn children is a **hull**: a labelled rectangle around them. A node without drawn children is a **box**. Placement measures the tree bottom-up and places it top-down, packing siblings into rows.

There is no solver. A force layout would have to be seeded, cached, and explained, and it would move when nothing changed. Rows are deterministic, run in one pass, and never invent a crossing the input order did not already imply. A layered solver is a replacement for `layout.rs`, not for its callers.

Authored `layout.toml` positions pin **leaves only**. A hull's rectangle is derived from its children, because that rectangle is a claim about what is inside it, and a hand-written box is a claim that goes stale the moment a child moves. This keeps the invariant that deleting `layout.toml` changes the picture and nothing else.

A hull whose children are already drawn is a **group**; clicking it reads the domain. A box with undrawn children is a **door**; clicking it goes in a level. The same gesture means "go deeper" only where deeper exists.

## Consequences

The flow view at level 2 now shows fifteen labelled domains containing forty-nine modules, which is the shape of the system rather than a list of its parts.

Two bugs surfaced only because hulls made them visible: a row-height function that recomputed the first row instead of the current one (hulls overlapped), and authored positions that had been written before any renderer existed and encoded a picture that never existed. The second is the argument for pinning leaves only — the file was wrong, and nothing could have told us except looking.

Hulls cost nothing to compute and are the reason the outline and the flow agree: both are projections of the same tree.

## Revisit when

A workspace exceeds roughly three hundred boxes at one level and the row packer produces rows that are mostly whitespace, or when a view needs edges to influence position. Both are solver problems, and both belong in this file.
