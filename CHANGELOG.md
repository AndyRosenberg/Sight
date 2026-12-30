# Changelog

The version follows the format, not the app. See [docs/release.md](docs/release.md).

## 0.3.1

The format is the same. The camera keeps its promise.

**A feature opens at its first step.** `sight app <repo> --feature <id>` and a
`pane=walkthrough` link now start a declared walkthrough at step one, and the
level is raised before the first read. One slice is fetched instead of two, and
the first card lands where the second fit used to leave it: near the top of the
pane, where the reading starts.

**The zoom is chosen once.** A selection arriving while the first fit was still
gliding used to compute its reveal from a half-finished camera, re-centring the
card at the old scale. That was the pinch-shrink that followed a click, and the
reason the first card sat low in the pane. A reveal now reads the camera the
reader is being taken to, never the one on screen mid-tween. The first fit is
the only automatic zoom change; afterwards a new map, a level change, a resize,
or a selection keeps that scale and only pans. A wheel or drag sets the scale
the rest of the window keeps.

**The reading pane is wider by default.** 800 points instead of 440, matching
the reference layout. A saved resize still wins, and a double-click on the
splitter resets to 800.

## 0.3.0

The format is the same. The window has a camera, and it has ears.

**A feature can open as a path.** A feature may declare `views/walkthrough.toml`
to make its existing map order, beats, and anchors the default narrative
reading. The walkthrough stays a projection of those files: it does not invent
prose or become another source of truth. Prose remains the fallback, and an
explicit story or code link still wins.

**The agent can open the reading directly.** `sight app <repo> --feature <id>`
opens the feature's default reading, including its declared walkthrough. In an
already-open window, `sight emit walkthrough.updated --subject feature:<id>`
refetches the files and opens that reading without requiring the human to find
the tab. Ordinary feature events still do not steal the reader's place.

**The view goes where you clicked.** Opening a domain used to draw its children
in the bottom-left of an empty pane, because the frame was measured around wire
corridors that run outside the boxes: five boxes in a corner of a frame that was
mostly lane. The frame is the boxes now, and a wire contributes only the part of
itself that lies near them, so a drill lands on what was opened, centred, with
every box on the path lit.

**A selection is a place.** Clicking a box, following a link out of a story, or
landing on a filter hit pans the view to that box when the frame does not
already hold it. The zoom does not change: a picture that re-scales under a
click loses the place the reader was keeping. A reveal clamps against the frame
*and* the box, because clamping to the frame alone re-centres the frame and
leaves the box off screen — the exact case a reveal exists for.

**A change of place moves rather than teleports.** A 240 ms eased tween, so the
eye can follow which box became which region. Any wheel or drag cancels it: the
reader's hand outranks the animation. A camera already on its way to a place is
not restarted for the same numbers, which matters because measuring a caption
moves a wire, and a wire that moves asks for the frame again a frame later.

**The agent can speak.** `sight emit <type> --subject <id> [--path <file>]`
writes one line of JSON to a local socket, and an open window re-reads what it
is showing. The direction is the one LSP uses for its socket transport and
`emacsclient` has used for decades: the long-lived reader binds, the short-lived
writer connects, writes, and leaves. Nothing is listening is exit 0, because the
human not having the window open is not an error.

**Files are the truth; events are notifications.** The window never trusts a
payload. An event is a reason to look, so the answer is the same calls a click
makes — if the file did not change, the same bytes come back and nothing moves.
A burst becomes one read, on a trailing edge of 140 ms, because an agent writes a
node, its story, and an anchor within a few milliseconds and three reads of one
workspace for one picture is three times the work. There is no watcher and no
timer: a dropped line costs a stale picture, never a wrong one.

**A first event may name a place.** An event whose subject is a feature moves
the reader into it, but only while the reader has chosen no place of their own.
An agent that opens the window and starts working pulls the reader in with its
first `feature.updated`, and the events after it draw live inside. Once the
reader has clicked a box or picked a reading, the event stops steering: the hand
outranks the agent, and the switch itself pushes a history entry, so back
returns to the whole system.

**One name, two languages.** The channel is a string in Rust and a string in
TypeScript, and neither can import the other, so a test reads both files and
compares them. A listener on a name nobody emits is silent, which is exactly the
bug nobody would find by using the app.

## 0.2.5

The format is the same. The picture is not.

**The flow is a flowchart.** Rows are steps, an arrow is a relation, and nothing
is drawn inside anything. A box's row is its hop distance from the start,
counted forward only, so the start is always the top row and a caller of the
start is never drawn above it. A row is ordered by what points at it, then
clustered by domain for colour. A band between two rows is as tall as the wires
that cross it, one lane each, so space is counted instead of guessed. A stage
wider than the pane is split into lines that sit closer together than two
stages do, because they are one stage.

**There is one view.** The folder view, `layout.toml`, the `layout` query
parameter, and the toggle are gone. A folder whose children are drawn is the
filing system, not a step, so it is not drawn. Where a box goes is computed from
the map on every read, so two opinions about one picture cannot drift.

**A wire never crosses a box.** Routes are orthogonal and travel only through
empty bands: same row goes under, one row down crosses the band, anything else
goes round an outside track and re-enters through the band above its target. A
caption sits on its own wire's lane and is dropped rather than placed where it
would cover something.

**A box says what it does, and an arrow says what it is.** Every card carries the
node's summary sentence, wrapped by the browser rather than counted by hand.
Every wire carries its relation, written on the line in darker ink when there is
prose behind the word. The red story dots are gone: a page of dots is a page of
confetti.

**The verb waits to be asked for.** Twelve verbs on twelve wires is a page of
words competing with the boxes, and a reader who wants the shape does not need
them. A verb appears when the reader hovers its wire or either box it joins, in
place, because the room for it was measured whether or not it is drawn. A wire
that goes straight down has no run to write along, so its verb sits beside it on
its own lane, and the second verb down one column takes the other side.

**A condition is a gate on the wire.** The bead sits where the wire leaves its
box and the sentence sits further along the same wire, so the wire is the
thread. Only the arrows inside the story being read carry conditions.

**An edge can name the code that decides it.** `[[edges.anchors]]` points at the
function that tests a condition, held to the same rules as a node's anchor. The
checker and the code pane share one resolver, and it skips comment lines,
because a comment names things and declares nothing.

**`sight check` names no code it cannot emit.** The three `layout.*` codes went
with the layout file, and the contract test caught the document before the
release did.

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
