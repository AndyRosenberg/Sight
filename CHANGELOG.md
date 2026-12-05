# Changelog

The version follows the format, not the app. See [docs/release.md](docs/release.md).

## 0.2.0

The format is the same; the promise to an agent is bigger.

**Every rule is in the contract.** `docs/agent-spec.md` now names all sixty
codes `sight check` can report, one line each, with which ones fail a build and
which ones only fail `--strict`. A test reads the checker's own source and the
table in the contract and fails if either names a code the other does not, so
the document cannot drift from the code in either direction.

**A bundle to copy that is not this repository.** `examples/ledger/` is a small
Python program — a book of amounts, two verbs, one total per currency — with a
bundle of five nodes, two domains, one feature, one edge story, and a walk. It
passes `sight check` with no errors and no warnings, CI runs the same checker
on it, and the contract points at it before it points at this repository's own
bundle.

**The map is true again.** The 0.1.3 work replaced the ranked flow with a
nesting, and this release rewrites the four node stories and the two edge
stories that still described columns, ranks, and hulls. The checker passed
throughout, which is the reason a release needs a person to read the map.

**A condition sits on its arrow, and opens its story.** A caption on an arrow
that bows out to the side used to take its height from one point of the curve
and its width from another, which left it floating in the margin beside
nothing. It now reads the curve it belongs to and walks it for a spot clear of
the boxes, and it carries a dot when there is prose behind it. Clicking one
opens the edge the bundle declares, not the pair of boxes the coarse level drew
in its place — the story was written for the first and the second has none.
The relation on a nested box is a door too, for the nesting edges that have a
story and no condition to hang it on.

Nothing in the format changed. A bundle written for 0.1.0 opens in 0.2.0 and
draws differently, because the layout is a reading of the same facts.

## 0.1.3

The flow became a story with a shape.

**A flow is a nesting.** The outermost box is the flow itself, the boxes inside
it are what it needs in the order it needs them, and each of those holds what it
needs in turn. Depth is importance, so the outline alone tells the story. A box
that holds nine things is drawn big, because it holds nine things. Nothing is
dropped: a box the flow cannot reach is drawn apart and dimmed, and a pan finds
it. See [ADR 0019](docs/decisions/0019-the-flow-is-a-nesting.md).

**Two directions, one tree.** Top-down starts at what a person experiences and
nests inward to the end result; bottom-up starts at the work itself and nests
outward to what it moves. The direction is a parameter of the request —
`?direction=bottom_up`, `sight view flow --direction bottom_up`, or a feature's
flow view `options.direction` — and never a switch in the chrome.

**The relation is written on the box.** A nested box says how it got there
("calls", "feeds", "opens") instead of drawing an arrow that says the same
thing, and a condition on that relation hangs above its title.

**Readable at a glance.** The picture opens as large as it can while still
showing the story, with a floor below which labels stop being readable, and it
starts at the left and the top of a picture too big to fit rather than in the
middle of it. A caption settles near the arrow it belongs to or stays where it
is, instead of sliding down the page to find empty room.

## 0.1.2

Every story in the bundle, not just the first one.

**A feature is a reading.** The header names the story you are in and lists the
rest. Picking one lights the parts it is about, dims the rest without removing
it, frames the story rather than the wall, and puts its Before, Pressure,
Decision, and Cost in the reading pane with its beats and its cast. Clicking a
part of the cast is how a reader gets from a story to the code it is about.
`?feature=<id>` is part of the address, so flipping is a navigation. See
[ADR 0018](docs/decisions/0018-a-feature-is-a-reading.md).

**The whole system is the default.** A bundle used to open on whichever feature
sorted first, which dimmed four domains and called them unimportant. With no
`feature` the map now draws every box, lights every one, and marks no change,
because a change only exists relative to a story.

**`sight --version`.** Which binary you have is the first question after a
download, and it was the one the command line could not answer.

## 0.1.1

The picture became a story about one place, and the checker stopped guessing.

**The walk.** A bundle may name two places to start reading: `[walk] entry` is the action a person takes and `[walk] root` is the atomic thing everything else is made of. The window turns them into "from the click" and "from the table"; either one ranks the boxes by hop distance from that start instead of by pipeline order, dims what the start cannot reach, and frames the walk rather than the wall. `?from=<id>` is part of the address, so a link lands on exactly what the sender saw. `sight view flow --from entry` answers the same question in a terminal. See [ADR 0017](docs/decisions/0017-walks.md).

**Conditions you can read.** A `when` is drawn as a pill on its arrow, sized by the browser, moved until it clears everything already placed, and painted above the boxes so a caption is never under one. The pill is the target: clicking it opens the edge story, and a legend says what a dashed arrow means.

**Sessions you can walk back through.** `?session=` is in the address bar. The picker at the top of the session pane lists the eight most recent, newest first, with dates and beat counts; "All N sessions" opens an index grouped by feature. A session the app started used to arrive with no date at all, because the app wrote `started_unix` and the loader read `started`; the loader now reads both.

**The checker.** An anchor naming a symbol the file does not have is a warning. An anchor that climbs out of the workspace is an error, because the window it was given cannot open it. A top-level key in `workspace.toml` that nothing reads is named rather than silently ignored. A `when` with no story behind it is a warning. The anchor-line rule lives in Rust once, so the pane and the checker cannot disagree.

**The command line.** `sight show <id>` reads its argument as a node id, `sight help` prints usage and exits 0, and `sight view flow --from` takes a node id or one of the two names a walk declares.

## 0.1.0

The first tag: a stranger clones the repository, runs the app, and reaches a working map of a repository without asking a question. Map, story, and source at three zoom levels; a code pane that edits and refuses a save when the file moved under it; signed macOS bundles; a CLI that validates a bundle and briefs an agent.
