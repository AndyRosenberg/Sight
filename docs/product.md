# Product

## The problem

A developer using an LLM now reviews more code than they write. The review is slow for a specific reason: the diff shows *what changed*, but not *the shape of what changed*. To judge it, you have to reconstruct the architecture in your head, then walk the PR file by file, then decide where the reasoning went wrong.

Comments were supposed to carry that context. They don't. They rot, they interrupt reading, they explain the line instead of the system, and LLMs produce them in bulk. The result is code littered with narration that nobody trusts.

What is missing is a place for understanding that is **outside the code, close to the code, and structured enough to navigate**.

## The insight

Understanding is a path, not a page.

You do not want a wiki. You want to start with the shape of the change, notice the part that feels wrong, drill into that node, read two paragraphs about why it exists, and land on the exact function. Three clicks, each one narrower.

That path has three layers, and each layer has views:

### 1. The visual layer

A diagram of the feature: the nodes involved, the edges between them, and which parts changed. Not the whole codebase. The current change, plus the minimum surrounding architecture needed to understand it.

The visual layer answers: *What is the shape? Where is the risk? What did the agent touch?*

The shape is not only code. A nightly job, a one-off script, an environment variable, a secret, and a feature flag all change what the software does, and none of them is a function you can call. They are nodes too, with their own facts: a job has a trigger and a failure mode, a flag has an owner and a date to die. Without them the map shows half the system.

The first view is a flowchart. It is the front door, not a decoration. Later views — timeline, matrix, diff, swimlane — answer different questions about the same model. A view is a projection, never a second source of truth. The shape decides the view: triggers and calls are a flowchart, a key read in forty modules is a matrix, a schedule is a timeline.

### 2. The narrative layer

A short narrative for the feature and for each node. It answers: *What was true before? What forced this? What did we choose? What does it cost now?*

Stories are prose, not bullet soup. They are anchored: every claim can be traced to a node, and every node to a symbol. The story is the replacement for comments — but it lives beside the code, versioned with it, and written for a reader who is deciding whether to trust the change.

Prose is the first narrative view. A decision log, a guided walkthrough, or a before/after comparison can arrange the same prose for a different question. None of them invent claims.

### 3. The code layer

The anchored file, opened at the symbol under discussion. Editable in place. The story and the code share one buffer model, so a fix and its explanation can land in the same pass.

The code layer answers the final question: *Is this actually what the story says?*

## Live mode

The path is not only for finished work. While an agent is building, the visual layer updates in place: nodes appear, edges change, stories fill in, and decisions surface as files. The human answers a decision without leaving the map.

The agent writes the system and its explanation in small steps. Sight shows the shape forming. The human can redirect before the wrong shape hardens.

This is how Sight itself is built. If live mode is not pleasant on Sight, it is not ready.

## Principles

1. **The change is the unit.** The default workspace is a feature, not a repository. Architecture is context around the change.
2. **Prose lives beside code, never inside it.** No explanatory comments. `.sight/` holds the narrative.
3. **One subject per folder, one concern per file.** A feature folder contains its metadata, map, layout, and story as separate files. A node folder contains its facts and its story.
4. **Data is TOML; prose is Markdown.** Facts are parseable. Narratives are readable. They never share a file.
5. **Anchors, not line numbers.** A node points at `path#kind:Symbol`. Lines are hints, never identity.
6. **Progressive disclosure.** Show the feature. Expand to domains. Open a node in its own window. Never render the whole graph at once. Each layer has views; each view hides detail without inventing it.
7. **The map must earn its edges.** If an edge does not help explain the change, leave it out. A readable map is an argument, not a dump.
8. **Deterministic core, agentic edges.** The app loads, validates, and renders. Agents write narratives. The app never silently invents prose.
9. **Plain files or it didn't happen.** If you delete the app, the understanding is still in the repo and still readable in a text editor.
10. **Dogfood the readability.** The same rules that make a good `.sight/` tree make a good source tree: small modules, clear names, explicit boundaries, no comments papering over confusion.
11. **Understanding and changing are one loop.** The visual layer, the narrative layer, and the code are the same workspace. Leaving for another app breaks the loop at the moment it matters.
12. **The visual layer is the front door.** Open a feature and see its shape before reading a sentence. The flowchart is the first view, not the only one.
13. **Live while it is being built.** When an agent is working, the map updates and decisions are files. The human steers the shape, not just the diff.

## What Sight is not

- **Not a replacement for a full IDE toolchain.** No debugger, terminal, or build-system UI in v1. It is an editor with a map and a narrative layer, and it can hand off to an external tool when one is better.
- **Not a wiki.** Stories are tied to anchors and features; orphan documentation is a lint warning.
- **Not a graph database.** There is no server and no query language. Files are the database.
- **Not a chat app.** Compose is a bridge to an agent, not a chatbot inside the visual layer.
- **Not a replacement for tests.** A story explains intent; tests enforce behavior.

## Who it is for

A developer who reviews LLM-generated changes and needs to rebuild the mental model quickly. Also useful for onboarding: the same map and stories explain an unfamiliar area without a meeting.

## Success criteria

- Open a feature and understand its shape in under 60 seconds.
- Watch an agent add a node and change an edge without refreshing or reading a log.
- Answer a blocking decision in the visual layer and see the agent continue.
- Answer "why is this here?" in three clicks or fewer.
- Identify an uncovered changed file without reading the diff.
- Read a node story and predict where a bug would come from.
- Remove every explanatory comment from a module and lose no understanding.
- A new contributor can navigate a feature using only the map, stories, and anchors.
- Fix a function and rewrite its story without leaving Sight.
