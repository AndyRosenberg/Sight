The agent domain is a bridge to a process, not a model. It builds a context packet from the current subject, selection, and diff; sends it to a configured command; streams the output; and parses proposed edits into patches.

The human reviews a patch before it touches a buffer. The domain never hides a process or a file write: every action has a visible log line and an approval where trust has not been established.

The agent can write code and `.sight` files. It cannot silently rewrite the workspace.
