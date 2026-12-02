## What changed

The map learned two gestures instead of one. Up follows the hierarchy and is derived from the id, so it is always available; back follows the session and is the browser's own history, because the URL is the subject and nothing keeps a second stack that could disagree with the address bar.

A matrix joined the flow and the outline. It answers the question a drawing cannot: where the coupling sits, and whether a group of nodes is a module or a pile. Rows are ordered by domain and then by id, never by degree, so two pictures a day apart can be compared.

Connections got stories. An edge may name itself, and `edges/<id>.md` beside the map explains why the two are joined. The arrows were the last part of the map with nothing behind them.

Sessions became a primitive: one folder, one story, one `base` commit. The scoping is `git diff <base>` rather than bookkeeping, so the session cannot claim a change it did not make.

The prose check learned to read the first sentence. It found twelve stories in this repository that opened by repeating their own summary.

## Why it went that way

The navigation question started as "breadcrumbs or a back button" and turned out to be two different questions wearing one word. Obsidian needs a plugin for the hierarchical half because a wiki link is a flat edge with no type; here the id is already a path, so that half is free. The session half is not free anywhere, and the cheapest place to keep it turned out to be the browser.

The edge story was the hard one, because an edge is not a folder and the format is built on folders. Naming the edge and putting its prose beside the map keeps the rule intact: a name resolves to a file next to the thing that declared it, the same way an anchor resolves to a symbol next to the code.

The lede check was written before the stories were fixed, deliberately. A lint that passes on its author's prose is a lint that has not been tested.

## What is left

The session scope is a file list and not yet a filter on the map. `sight session diff` prints the files; nothing draws them yet. Live mode still has no socket, so a session is written by the agent at the end rather than appended to as it happens. Both are the same next step, and it is the one that makes the map move while the agent works.

## What this session is for

It is also the first session, which is why it exists at all. A session is a folder with one commit hash, so what it changed is `git diff 8a45ce2` and nothing has to be recorded twice. If that turns out to be too little to be useful, the fix is a better story, not more bookkeeping.
