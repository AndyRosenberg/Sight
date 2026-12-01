The agent is a process, not a panel. Sight does not embed a model or hold an API key. It builds a packet, starts a configured command, streams the output, and turns proposed edits into patches.

The packet is bounded: the current subject, the selection or visible range, the feature objective, the diff, the affected nodes, and the stories that already exist. Dumping the repository produces worse answers and a larger bill. The packet is Markdown plus a file manifest, so a human can read exactly what was sent.

The return path matters more than the request. An agent that writes files directly is impossible to review and impossible to stop. Sight asks for patches. Each patch carries the hash it was built against, each hunk is shown as a diff, and nothing touches a buffer until the human approves it. A rejected hunk leaves the file alone. A conflicting hunk is shown as a conflict, never force-applied.

A choice that blocks the agent becomes a decision file. The agent writes the question, the options, and the consequence of each. The human chooses in the visual layer, and the agent reads the answer from disk. The decision stays in the feature folder after the branch merges.

Watching is the obvious way to notice a write, and the wrong one. Every watcher is three implementations and a silent polling fallback. So the writer announces: one line, one short-lived command, one socket the app already owns. If nobody listens it exits zero. Correctness never rests on the message arriving; the files were always the truth.

The same rule applies to `.sight` files. The agent can propose a story or a map change. The validator checks it. The human reads it. The narrative never appears as a side effect of a code edit.
