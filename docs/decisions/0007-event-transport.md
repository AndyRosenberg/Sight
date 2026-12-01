# 0007 — Events arrive by push, over a socket the reader owns

Status: accepted. Supersedes the `sight watch` process in [0006](0006-live-and-views.md).

## The question

Live mode needs the app to learn that a file changed while the agent works. There are exactly four ways a process can learn that another process changed something on disk:

| Mechanism | What it costs |
|---|---|
| Poll on a timer | A timer in the app, latency up to the interval, and full re-reads on every tick. |
| Watch the filesystem | A watcher thread in the app, and a polling fallback on any filesystem the kernel cannot observe. |
| Be told | A channel from the writer to the reader. |
| Ask the human | A refresh button. |

The first two are rejected. Polling spends work proportional to elapsed time instead of to change. Watching is not a mechanism, it is three mechanisms with a fallback: `inotify` on Linux, `FSEvents` on macOS, `ReadDirectoryChangesW` on Windows, plus `poll` when the directory is on a network mount, a bind mount, inside a container, or has exhausted the watch limit. Every watcher that people trust in production has a polling observer behind it, because watchers fail silently. A silent failure is the worst kind of failure in a system whose job is to tell the truth about what exists.

The fourth is rejected because it deletes the feature. A human pressing refresh is not live mode.

That leaves one: the writer tells the reader. The rest of this record is about doing that without introducing the thing the first two were rejected for.

## The mistake in the previous design

`sight watch --json` was a long-lived process that watched files and printed events. It was a watcher wearing a CLI's clothes. It added a third process to a two-process system, and it made the event stream depend on that process being alive and correctly installed. If it died, live mode died, and nothing said so.

The fix is to remove the watcher entirely, from both sides.

## The design

One envelope, two transports, one rule.

The rule is unchanged: **files are the truth, events are notifications.** Nothing in the system is allowed to depend on an event having arrived.

The envelope is unchanged. The transport is a detail of the reader, not of the protocol.

### Transport A — spawned (the simple case)

The app starts the agent as a child process and speaks newline-delimited JSON on the child's stdin and stdout. This is the shape the Agent Client Protocol standardised: the client launches the agent as a subprocess, messages are JSON-RPC delimited by newlines, and stderr is free for logs. There is no discovery, no port, no socket file, no orphan. The lifecycle is the process tree's lifecycle: the agent cannot outlive the window that started it, and the window knows when it exits.

This is the default. It is the smallest possible system: two processes, one pipe, owned by the parent.

### Transport B — attached (the agent is already running)

The common case is that the human already has an agent in a terminal, and does not want the app to own it. Then the app is the listener and the agent's tool calls are the writer.

The app binds a local socket at `.sight/run/<workspace-hash>.sock`. The agent calls a one-shot command after each write:

```bash
sight emit node.changed --subject node:editor.buffer --path .sight/nodes/editor/buffer/node.toml
```

`sight emit` connects, writes one line, closes, exits 0. It is not a daemon. Its lifetime is a few milliseconds and it holds no state. If nothing is listening it exits 0 and does nothing, because the human not having the app open is not an error.

The direction is the one the Language Server Protocol uses for its socket transport, and for the same reason. The maintainer's note on it is exact: *"for connection timing issues the server is actually a client and the client is the server in terms of opening the ports. When you specify a socket transport the client is listening on that port for a connection."* The reader listens because the reader is the long-lived thing. The writer connects because the writer is the short-lived thing. Emacs has worked this way for thirty years: `emacsclient` is a one-shot program that talks to a running server and exits.

`interprocess::local_socket` gives one API for this: a Unix domain socket on Linux and macOS, a named pipe on Windows. The protocol does not name the primitive, only the requirement: a local, permission-checked, connection-oriented byte stream.

### Why this is not "a process you have to run"

Three different things get called a process, and only one of them is a cost.

| Thing | Lives for | In Sight |
|---|---|---|
| A GUI app | Hours | The window. It is the product. |
| A daemon | Hours, no window, serves nobody visible | None. |
| A one-shot command | Milliseconds | `sight emit`, `sight check`, `sight resolve`. |

The previous design added a daemon. This one adds a socket file descriptor inside a process that already exists, and a command that exits before the shell prompt returns. There is no timer anywhere in the app, and no watcher thread.

## Recovery without polling

If events are notifications, a missed event must not corrupt anything. The app reconciles at three moments, none of which is a clock:

1. **On connect.** The listener's first act with a new connection is to ask for the current state. There is no assumption that the connection has been open since the beginning.
2. **On user intent.** Opening a workspace, focusing a window, or pressing `⌘R` re-reads. A human action is a legitimate reason to re-read; a timer is not.
3. **On save.** Any write the app performs revalidates the resources it touched.

A snapshot is cheap: walking a tree of small TOML files is a directory read, not a query. The budget is already 2,000 nodes in under 300 ms.

## What this buys, stated as invariants

| Invariant | Holds because |
|---|---|
| Correctness never depends on an event | Files are read at connect, on focus, and on save. |
| Freshness never depends on a timer | Events push within milliseconds of the write. |
| A missing app never blocks the agent | `sight emit` exits 0 when nobody listens. |
| A dead app never loses work | The agent wrote files, not messages. |
| A dead agent never leaves a broken view | Writes are temp-and-rename, so a node is whole or absent. |
| Two windows cannot disagree | One listener per workspace hash; a second app instance focuses the first. |
| A stale socket cannot wedge startup | Bind failure unlinks and rebinds. |

The last row is the only piece of unglamorous engineering here, and it is the one that decides whether the feature feels solid. A stale socket is a file whose owner is gone. Unlink, bind, continue.

## The honest limitation

If the agent edits with its own tools and never calls `sight emit`, the app does not update live. That is the price of not watching, and it is the right price. Liveness is best effort. Truth is not.

Three things keep this from mattering in practice. The agent contract already says the agent writes `.sight/` files one node at a time, and the brief hands it the exact commands. `sight emit` is one line in that contract, next to the write. And when the human does anything — clicks a node, focuses the window, switches a feature — the app re-reads.

A protocol that says "notify me, and if you forget I will still be correct" is stronger than one that says "I will watch you, and I will be correct unless the kernel disagrees."

## Precedent

- **Language Server Protocol** — stdio, sockets, and named pipes are all valid; the client listens on a socket transport; the message format is identical across transports.
- **Agent Client Protocol** — the client launches the agent as a subprocess over stdio, and custom transports are allowed as long as the message format and lifecycle are preserved. The transport is deliberately not part of the protocol.
- **Debug Adapter Protocol** — same split, same reasoning.
- **`emacsclient`** — a one-shot client and a long-lived editor server, for decades.
- **D-Bus** — short-lived clients signalling a long-lived service, with the bus as the listener. Sight does the same thing without requiring a bus, because macOS and Windows do not ship one.

## Consequences

- `sight watch` is removed from the CLI, the protocol, the architecture, and the roadmap.
- `sight emit <type> [--subject] [--path]` is added. It is a no-op with no listener, and it never fails the agent.
- `notify` is removed from the stack. No watcher thread, no debounce timer, no ignore list to maintain.
- The app binds one local socket per workspace and owns its lifecycle.
- The spawned path speaks the same envelope on stdio, so one parser serves both.
- Conformance level `Live` becomes: bind a socket, accept the envelope, read and write decision files. A CI job can implement it by writing events to a file and diffing the bundle, which is what the check already does.

## What would change this decision

If a platform loses local sockets, or if an agent runtime cannot make a subprocess call, the envelope still holds and only the transport changes. That is the point of keeping them separate. What would not change is the rule: files are the truth. A design that needs the event stream to be correct is the design this record exists to prevent.
