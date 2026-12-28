# Live Mode

The point of Sight is not to read a finished change. It is to watch the system being built and decide while it is still soft.

Live mode opens the visual layer beside a running agent. As the agent writes code and `.sight` files, nodes appear, edges change, stories fill in, and decisions surface. The human can answer a decision without leaving the map.

## The rule

Files are the truth. Events are notifications.

An event says *what changed*. The reader then refetches that resource and revalidates it. It never trusts an event payload as the new state. If the channel drops, the workspace on disk is still correct, and the reader recovers by reading it.

Nothing in the system is allowed to depend on an event arriving. That single rule is what lets the transport be simple.

## How events travel

The envelope is the same everywhere. The transport is a detail of the reader.

```json
{
  "v": 1,
  "seq": 42,
  "ts": "2026-11-29T18:22:04.120Z",
  "type": "node.changed",
  "subject": "node:editor.buffer",
  "payload": { "path": ".sight/nodes/editor/buffer/node.toml" }
}
```

`seq` belongs to the reader, not the writer. A writer is one shot: it connects, sends one line, and leaves, so a number it put on the line would always be one. The reader counts what it has heard, and a gap is the one thing the number is for — it says a line went missing, which is worth knowing and is never worth acting on beyond reading the files again.

**Spawned.** When the app starts the agent, it owns the child's stdin and stdout and reads newline-delimited JSON from them. No socket, no discovery, no orphan: the agent cannot outlive the window. This is the default, and it is the smallest system that works.

**Attached.** When the agent is already running in a terminal, the app listens on a local socket at `.sight/run/<workspace-hash>.sock` and the agent's tool calls write to it:

```bash
sight emit node.changed --subject node:editor.buffer --path .sight/nodes/editor/buffer/node.toml
```

`sight emit` is a one-shot command. It connects, writes a line, and exits. If nothing is listening it exits 0 and does nothing, because the human not having the window open is not an error. There is no daemon, no watcher, and no timer anywhere in the app.

`--path` is the file that changed, which is the one place in the command line where it does not mean the bundle: the bundle is the positional, so `sight emit node.changed . --subject node:web` reads the way every other verb reads. `--print` adds a line on stderr when nobody was listening, which is what a script wants when it is checking its own wiring.

The socket is named by the workspace, so two windows on two bundles never share a door. It lives in `.sight/run/`, and in the system temp folder when the bundle sits too deep for a socket name — a Unix socket address is about a hundred bytes, and a path is longer than that sooner than anyone expects.

The direction follows the Language Server Protocol's socket transport: the long-lived reader listens, the short-lived writer connects. Emacs has done the same with `emacsclient` for decades.

## Event types

| Type | Meaning |
|---|---|
| `session.started` | An agent session began. Carries the feature id and command. |
| `session.status` | Working, waiting, blocked, done. |
| `file.changed` | A tracked file changed on disk. |
| `node.added` / `node.changed` / `node.removed` | The node index changed. |
| `edge.added` / `edge.changed` / `edge.removed` | A map changed. |
| `feature.updated` | Status, objective, base, or head changed. |
| `story.updated` | A story or beat changed. |
| `walkthrough.updated` | A declared walkthrough's map, beats, or anchors changed. |
| `anchor.resolved` / `anchor.broken` | An anchor moved or stopped resolving. |
| `check.completed` | Validation finished. Carries counts, not the full report. |
| `decision.requested` / `decision.resolved` | A decision opened or closed. |
| `agent.note` | A short status line for the activity strip. |

For a walkthrough, the subject is `feature:<feature-id>` and the payload names
the changed file when one is known:

```bash
sight emit walkthrough.updated --subject feature:001-let-them-in \
  --path .sight/features/001-let-them-in/map.toml
```

The event does not carry the walkthrough. The reader refetches the feature and
opens its declared walkthrough, even when another feature or node was already
selected. This is the agent's explicit request to show that reading. Ordinary
feature events still do not steal the reader's place. A feature without a
declared `views/walkthrough.toml` has no walkthrough to open. To open the same
reading without an event, use `sight app <repo> --feature <feature-id>`.

Events are coalesced at the reader. A burst of writes becomes one refetch of the affected resources.

## Recovery

The reader re-reads the workspace at three moments, and none of them is a clock.

1. **On connect.** A new connection begins by asking for current state, not by assuming the connection has been open since the beginning.
2. **On user intent.** Opening a workspace, focusing a window, or pressing `⌘R` re-reads. A human action is a reason to re-read; a timer is not.
3. **On save.** Any write the app performs revalidates the resources it touched.

This is why a missed event is a cosmetic problem and never a correctness problem.

## Decisions

A decision is a file, not a chat message.

```text
features/000-base-editor/decisions/0001-flow-direction.toml
```

```toml
schema = 1
id = "0001-flow-direction"
title = "Which direction should the flow run?"
question = "Left-to-right reads like a pipeline. Top-to-bottom reads like a hierarchy. Which fits this map?"
status = "open"              # open | decided | rejected
blocking = true
created = 2026-11-29

[[options]]
id = "lr"
label = "Left to right"
consequence = "Reads as a pipeline; wider than tall."

[[options]]
id = "tb"
label = "Top to bottom"
consequence = "Reads as a hierarchy; taller than wide."

# Filled by the human, not the agent.
chosen = ""
rationale = ""
```

- The agent writes the question, the options, and the consequences.
- The human chooses in the app. The app writes `chosen`, `rationale`, `status`, and `decided`.
- The agent is told to stop after writing an open blocking decision. It continues when the human has closed it, which the next brief or the next turn reveals.
- A blocking decision is visible in the visual layer as a badge on the affected node.
- A decision with one option is not a decision. The validator warns.

Decisions are durable. They stay in the feature folder after merge and become the record of why the shape changed.

## The live experience

1. Open a feature. The visual layer shows the current map, even if it is mostly planned nodes.
2. Start an agent session from the brief panel. The status strip shows working, waiting, or blocked.
3. New nodes fade in. Changed edges pulse once. The agent's current node gets a thin outline.
4. A decision badge appears. Open it, read the options and consequences, choose, add a sentence of rationale.
5. The agent continues. The map settles. The narrative view fills in behind it.
6. When the session ends, `sight check --strict` runs. The result is the same gate as CI.

The human is not watching a log scroll. They are watching the shape change and answering the questions that only they can answer.

## Dogfooding

Sight is built in live mode.

- Keep a Sight window open on Sight's own `.sight/`.
- Run the agent against the current feature folder.
- The agent writes one node at a time, so the map grows visibly.
- Decisions are asked in the feature folder, not in the terminal.
- The same session produces the code, the map, the story, and the decision record.

If live mode is not pleasant on Sight itself, it is not ready.

## Safety

- Live mode observes by default. It does not grant the agent permission to write source without the normal patch approval.
- An event that names a path outside `code.roots` or `.sight/` is dropped and logged.
- The socket lives in `.sight/run/`, is created with owner-only permissions, and is unlinked when the workspace closes.
- A decision file is written atomically, like every other save.
- A crashed agent leaves the workspace valid. The map shows what was written, and the check says what is missing.

## Protocol

Live mode is part of the Sight Protocol, not a private feature of the app. Any reader can bind a local socket, accept the envelope, and write decision files. The app is the first client, not the definition.

The desktop window is the reader that exists today. It binds when it opens a bundle and rebinds when it opens another, one socket at a time. A browser tab has no such channel: `sight serve` answers one request per connection and pushes nothing, so a tab reads the files when it is told to and never on a timer.
