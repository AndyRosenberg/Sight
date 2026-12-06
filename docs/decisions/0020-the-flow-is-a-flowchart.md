# 0020 — The flow is a flowchart, and there is one of it

**Status** accepted, 2026-12-05. Supersedes [0012](0012-layout-is-a-tree.md) and
[0019](0019-the-flow-is-a-nesting.md).

## The problem

0019 made the flow a nesting: the outermost box was the story, and everything it
needed sat inside it, and everything *that* needed sat inside that. It was meant
to let a reader see importance as depth. In practice three things went wrong at
once.

Boxes inside boxes are read as containment, not as sequence. A reader who sees a
card sitting in a card assumes the inner one is part of the outer one, which is
true of a folder and false of a call. The picture said the wrong thing
confidently.

Nesting has no room for the wire. Once a relation became a box inside a box,
there was nothing left to draw an arrow on, so the arrows that did survive had
to cross the field diagonally, over the cards. A reader could not follow a
relation without losing the line behind a box.

And the app shipped a second view — the same nodes as a tree of folders — so
that a reader who distrusted the nesting could look at the same picture with a
different opinion. Two opinions about one picture is a decision the reader has
to make every time they open a window, and they have no grounds to make it.

## The decision

**The flow is a flowchart.** Rows are steps. An arrow is a relation. Nothing is
drawn inside anything.

- A box's row is its hop distance from the start, counted forward only. The
  start is always the top row; a caller of the start happens before the story
  and is not drawn above it.
- A row is ordered by what points at it (two passes of barycentre), then
  clustered by domain for colour only.
- A band between two rows is as tall as the wires that cross it, one lane each.
  Space is counted, not guessed.
- A stage wider than the pane is split into lines. The lines of one stage sit
  closer together than two stages do, because they are one stage.
- Wires are orthogonal and travel only through empty bands. A wire never
  crosses a box.
- Every arrow carries its relation, written on the line. Every box carries a
  sentence on what it does there. A condition is a bead where its wire leaves
  its box, and a sentence on that wire's own lane.

**There is one view.** The folder view is gone, along with `layout.toml`, the
`layout` query parameter, and the toggle. A folder whose children are drawn is
the filing system, not a step, so it is not drawn.

## The cost

A level with twenty-one boxes cannot be both complete and legible in one pane.
The fit therefore stops shrinking at a readable size and centres the story; the
rest is a pan away. The alternative — a legible fragment with its end cut off —
tells a reader less, because they cannot see what they are missing.

## What this replaces

- 0012 put positions in `layout.toml`. There is no layout file. Positions are
  computed from the map on every read, so two opinions cannot drift.
- 0019 nested. Nothing nests. Every relation is an arrow, and every arrow is
  drawn through empty space.
