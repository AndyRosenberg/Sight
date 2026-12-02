# 13. An edge may have a story, and the story is a file beside the map

Status: accepted
Date: 2026-12-01

## The question

An arrow is the smallest claim the map makes: "this calls that". Every box had a story and every arrow had a label, which is a caption rather than a reason. Where does the reason live when the thing it explains is not a folder?

## Options

**A sentence in the map.** `[[edges]] note = "..."`. One line, no new files. It mixes prose into TOML, which is the one rule the format has kept without exception, and it puts a paragraph in a file whose job is to be read by a loader.

**A story on the source node.** The reason `check` guards `brief` would live in `check`'s story. It would then be invisible to anyone reading `brief`, and the node story would grow a section per outgoing edge.

**A name and a sibling file.** The edge declares `id = "index-reads-model"`, and the prose is `edges/index-reads-model.md` next to the map that declared it.

## Decision

The third. An id is a file stem, not a path, so it resolves inside one known folder and there is nothing to get wrong. The edge belongs to neither endpoint, so it lives with the thing that declared it — the map — and a map's folder is the domain that drew it.

Two diagnostics make the pair honest. A named edge with no file is an error, because the reader would click an arrow and find nothing. A file with no edge is a warning, because it reads as documentation about a connection that no longer exists.

The budget is 120 words, and the first sentence carries the claim, for the same reason a node story does: an arrow is read once, by someone deciding whether the relationship matters.

## Consequences

Edges are asked for one at a time over the API rather than carried on every slice. A slice is drawn once and an edge is read once, so widening every arrow with prose would put the narrative layer inside the picture.

The map stays a graph. An edge story is not a node, gets no id in the level hierarchy, and never appears in a level count.
