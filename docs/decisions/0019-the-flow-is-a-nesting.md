# 0019. The flow is a nesting, not a scatter

Status: superseded by [0020](0020-the-flow-is-a-flowchart.md)

## The problem

The flow view ranked boxes by how far they sat from a start and then laid them
out in rows: rank one at the top, rank two below it, and so on. Two things went
wrong at once.

The picture stopped being readable. Every box went into the same field, so a
fifteen node domain arrived as a wall of cards at whatever scale fitted the
widest row. A reader could see that things were connected and could not see what
the thing *did*.

The picture also stopped being a story. A rank is a distance, and distance is
the one thing a flow is not about. A reader who opens a system wants to know
what happens first and what that needs, and rank order answers a different
question — how many arrows separate two boxes — which is a fact about the graph
and not about the work.

[0017](0017-walks.md) helped by moving the zero to a start the bundle names, but
it kept the rows. A walk gave the picture a beginning and still drew the
beginning as the top of a list.

## The decision

**A flow is a story with a shape.** The outermost box is the flow itself. The
boxes inside it are the things the flow needs, in the order it needs them. Each
of those holds what it needs in turn. Depth is importance, so the outline alone
tells the story: the thing at the top is what the flow is about, and everything
under it is what that thing requires.

This is one tree, and it reads from either end.

**Top-down** starts at what a person experiences — the click, the request, the
keystroke — and nests inward toward the end result. The most important thing is
what the reader meets first, and the machinery it needs sits inside it.

**Bottom-up** starts at the work itself — the table, the folder, the job — and
nests outward toward what it moves. The most important thing is the behaviour
underneath, and the things it touches sit inside it.

Both are the same system. Which one a reader wants is a fact about the reader,
so it is a parameter of the request and never a switch in the chrome. A flow
view written for one direction opens in that direction; a link may ask for the
other. `?direction=bottom_up` is part of the subject, like the level or the
feature.

The start is chosen in this order: an explicit `from`, then the walk's `entry`
for top-down and its `root` for bottom-up, then the graph's own ends — sources
read downward, sinks read upward — and finally the busiest box, if the flow is a
loop with no ends at all.

## Why not just fix the rank spacing

Because the shape was the problem. Rows can be spaced better, wrapped tighter,
and given more air, and a reader still has to hold fifteen boxes in their head
at once to work out which one matters. Nesting answers that by construction:
whatever is at the top level is what the flow is about, and a reader who reads
nothing else has still read the story.

It also makes the picture honest about size. A box that holds nine things is a
big box, drawn big, because it holds nine things. A scatter gives every box the
same card and hides how much is inside it.

## The cost

A deep story is a tall picture. Nesting spends vertical room, and a flow eight
levels deep does not fit on one screen at a legible size. The view fits what it
can, holds a floor below which labels stop being readable, and lets the rest be
one pan away. That is a real cost and the alternative — shrinking until it all
fits — trades a pan for a picture nobody can read.

Two relations now say the same thing in two places. A box inside a box is a
containment, and the arrow that would draw it is not drawn; instead the relation
is written on the child as a word. A reader who wants to click the arrow has to
click the box. That is a smaller loss than an arrow for every nesting, which
would draw a tree of boxes and then draw the same tree again as lines.

Containers are not steps. At the level a reader asked for, a box that holds
other drawn boxes is the filing system, not a step in the flow, so it is
filtered out of the flow's own node set. Without that rule a domain would appear
as its own child.

## Revisit when

A bundle nests so deeply that the top level is one box and the story is a single
column. At that point the flow is not choosing between things, it is reciting a
chain, and the view should say so — probably by flattening a chain of boxes that
each hold exactly one child.
