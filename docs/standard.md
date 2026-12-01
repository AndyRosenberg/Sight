# The Sight Standard

Every change carries a shape, a story, and anchors.

- The **shape** is the argument about architecture, shown visually first.
- The **story** is the argument about why, told in prose.
- The **anchor** is the proof that both still point at real code.
- The **decision** is the record of a choice the human made while it was still open.

A change without these is not finished. A story without an anchor is a blog post. A map without a story is a diagram of names.

## Invariants

1. **One subject per folder, one concern per file.** A feature folder holds metadata, map, layout, story, views, and decisions separately. A node folder holds facts and narrative separately.
2. **Facts are TOML; prose is Markdown.** No frontmatter, no mixed documents, no parser guessing.
3. **Anchors are typed symbols, not lines.** `path#kind:Symbol` survives refactors and reaches classes, functions, fields, constants, and variables. Lines are hints.
4. **The map is feature-scoped by default.** The durable architecture is one level down, in domain maps.
5. **The agent chooses the objective and the kind.** A bug, a refactor, and a feature use the same contract with different intent.
6. **The agent writes; the human approves.** Prose and patches are proposed, reviewed, and versioned.
7. **Validation is the gate.** `sight check --strict` is the same answer for the app, the CLI, and the agent.
8. **Context is bounded.** The brief carries the diff, the affected nodes, and the existing stories. It does not dump the repository.
9. **The narrative lives beside the code, never inside it.** No explanatory comments. The story is the comment that survives.
10. **Progressive disclosure.** Visual → narrative → code. Never the whole graph at once.
11. **One model, many views.** A view is a projection. It may hide detail; it may not invent it.
12. **Live is files plus events.** The event stream says what changed; the files say what is true. No invariant depends on an event arriving.
13. **A protocol, not a private format.** Any editor can read the bundle, resolve an anchor, and render a view.
14. **Nothing polls.** No timer, no watcher, no scan loop. Change is pushed by the writer, and a reader that misses one repairs itself by reading, not by waiting.
15. **Nothing runs unseen.** A job, a script, a service, a config key, a secret, and a flag are nodes with a schema, an anchor at their declaration, and a story. If it can change behaviour without a caller, it is on the map.
16. **The whole is always visible.** Every topology view opens at a level where the whole system is legible, and a level never hides a domain. Density is answered by coarsening, never by refusing to draw and never by narrowing the user's scope for them.

## What the standard guarantees

**To a human:** you can start at a feature, see its shape, read why it exists, and land on the symbol. You can disagree at any level and edit in place.

**To an agent:** there is one contract, one tree, one command, and one failure message per mistake. You do not have to invent structure or guess where a story goes.

**To a tool:** everything is a file with a schema and a versioned protocol. Diff, review, search, migrate, resolve, and render without a server. A second editor can implement it without our UI.

## What it refuses

- Comments that explain architecture inside a function.
- Documentation detached from an anchor.
- A graph of the whole repository as the default view.
- A narrative generated silently after a code edit.
- A custom grammar that only Sight can parse.
- A dashboard of metrics instead of an argument about shape.
- A view that invents facts the model does not contain.
- A decision that exists only in a chat log.

## Why a protocol, not a DSL

A DSL would make `map.toml` shorter. It would also make every agent guess a grammar, every editor need a plugin, and every diff less standard.

The artifact is not a diagram. It is a graph of facts, prose, anchors, and decisions, with several possible views. TOML and Markdown already express those, and every agent, editor, and parser understands them. The strictness comes from the schema, the validator, and the anchor grammar, not from a new language.

The protocol gives us what a DSL would provide — shared meaning and interoperability — while keeping a plain-file escape hatch. A compact authoring syntax can be added later as a front-end that compiles to the same model. See [decision 0005](decisions/0005-protocol-not-dsl.md).

## How the standard evolves

- The schema is versioned (`schema = 1`). A migration is a command, reviewed like code.
- The agent contract is generated from the schema (`sight spec`). It cannot drift.
- A new rule needs an ADR and a lint rule. A rule without a check is a suggestion.
- The narrative standard changes by example: add a rewrite pair, not a paragraph of advice.

## The test of the standard

Give an agent a 200-line contract and a diff. It should produce a valid feature folder, a readable story, and correct anchors without asking where anything goes.

Give a developer the same folder. They should open on the visual layer, find the riskiest node in under a minute, and reach the exact symbol in under three clicks.

Run an agent session with the visual layer open. A blocking decision should be answerable in under 30 seconds without leaving the window.

If either fails, the standard is not specific enough yet.
