# The Sight Protocol

Sight is a protocol for connecting architecture, narrative, and code. The app is its first implementation, not its definition.

The protocol is not a programming language. It has no control flow, no expressions, and no evaluator. It defines a small set of resources, one anchor grammar, one resolver contract, one view contract, and one event stream. Any editor can implement it.

## Layers

```text
bundle      .sight/ tree on disk
model       workspace, node, map, feature, view, decision
anchor      path#kind:Symbol
resolver    anchor -> range, or a typed failure
selector    scope + facets + radius -> a bounded set of nodes
views       visual, narrative, code projections
diagnostics one report shape for every tool
brief       the agent's task packet
events      what changed, not what is true
```

## Why a protocol, not a DSL

Mermaid defines a diagram language because the artifact is a diagram. Sight's artifact is a graph of facts plus prose plus anchors. TOML and Markdown already express those, and every agent, editor, and parser understands them.

A DSL would make the map shorter. It would also make the bundle unreadable without a Sight parser, force every editor to embed a grammar, and turn a schema change into a language change.

The protocol gives us the part a DSL would provide — shared meaning, validation, and interoperability — without a new syntax. If a compact authoring syntax is ever worth it, it can compile to this model. It would be a front-end, not a fork.

## Bundle

A bundle is a `.sight/` directory. It contains only files:

```text
.sight/
├── workspace.toml
├── nodes/<path>/node.toml
├── nodes/<path>/story.md
├── nodes/<domain>/map.toml
└── features/<id>/
    ├── feature.toml
    ├── map.toml
    ├── story.md
    ├── beats/*.md
    ├── views/*.toml
    └── decisions/*.toml
```

The tree is the index. There is no registry file and no database. A reader walks the tree, parses the resources, and builds the model in memory.

## Resources

| Resource | Format | Answers |
|---|---|---|
| `workspace` | TOML | What are the roots, budgets, and vocabulary? |
| `node` | TOML | What is this thing, and where does it live? |
| `map` | TOML | What is connected? |
| `layout` | TOML | Where is it drawn? |
| `feature` | TOML | What change are we looking at? |
| `view` | TOML | Which projection is open, over which selection? |
| `selector` | TOML or JSON | Which subset of the model is in scope? |
| `decision` | TOML | What choice is open, and why? |
| `story` | Markdown | Why is it shaped this way? |
| `beat` | Markdown | A close-up in the walkthrough. |

Facts are TOML. Prose is Markdown. They never share a file.

A selector is the fourth kind of small resource. It is data, not a query language: a scope, a set of fixed facets, one radius, one substring, one limit. It exists because no view may be unbounded, and because the app, the CLI, and the agent must agree on what is in scope. See [selection](selection.md).

## How the layers connect

The connection is a chain of stable ids, not glue code in the editor.

```text
feature.toml        objective, kind, base, head
  map.toml          nodes and edges: the architecture of this change
    node.id         stable id, e.g. editor.buffer
      node.toml     anchors: path#kind:Symbol
      story.md      why this node exists
  views/flow.toml   a projection of the map
  beats/*.md        close-ups, attached to nodes by beat id
```

- The map references node ids. It never defines a node.
- A node's story lives beside its facts. The id is the join key.
- An anchor connects the node to a code primitive: a class, function, method, type, field, constant, or variable.
- A beat is a narrative close-up. `beat = "03-the-buffer"` in the map points at `beats/03-the-buffer.md`.
- `[[node.id]]` links stories to each other without a separate link table.
- The resolver turns the anchor into a range. The code view opens there.

A variable is not a special case. It is a node with `kind = "variable"` or `kind = "constant"` and an anchor such as `src/models/user.rb#constant:User.MAX_LOGIN_ATTEMPTS`. The story explains the invariant, the unit, or the reason for the value. The map can show it as a leaf when the variable matters to the change.

No part of this chain belongs to the app. A second editor reads the same ids, resolves the same anchors, and renders the same views.

## Anchors

An anchor is the only link to code. It is a path plus a typed symbol selector.

```text
anchor   := path "#" [ kind ":" ] selector
path     := repository-relative path, forward slashes
selector := segment ( "." segment )*
segment  := identifier | identifier "[" integer "]"
kind     := class | function | method | type | variable | constant | field | module | decl
```

Examples:

```text
crates/sight-core/src/workspace.rs#method:Workspace.load
src/models/user.rb#class:User
src/models/user.rb#field:User.email
src/models/user.rb#constant:User.MAX_LOGIN_ATTEMPTS
src/app.ts#function:createApp
.env.example#decl:DATABASE_URL
.github/workflows/nightly.yml#decl:schedule
```

Rules:

- `path` is relative to the workspace root and must be inside `code.roots`.
- `kind` is optional. Without it, the resolver returns the best match and reports ambiguity if there are several.
- `selector` is a declaration path, not a line range. Lines are hints in `node.toml`, never identity.
- `[n]` disambiguates overloads or same-named siblings. Use it only when the resolver reports ambiguity.
- Local variables are allowed but unstable. Prefer fields, constants, and globals for durable nodes.
- `decl:` anchors a key declared inside a file rather than a symbol: a dotenv key, a TOML or YAML key path, a manifest's `metadata.name`. It is how a `config`, `secret`, `flag`, or `job` proves it exists. The resolver implements one rule per format and returns `unsupported` for a format it does not know. It never guesses.
- `planned = true` means the anchor is expected but the code is not written yet. A missing planned anchor is information, not an error.
- The legacy `Workspace::load` form is accepted and normalized to `method:Workspace.load`.

Anchors make the model portable. A VS Code extension, a Zed extension, and a Neovim plugin can all resolve the same anchor without knowing how Sight stores its index.

## Resolver

The resolver is a capability, not a library requirement. A tool can link `sight-core` today, and shell out to `sight resolve` once the language layer lands.

```bash
sight resolve "src/models/user.rb#method:User.save" --json
```

```json
{
  "v": 1,
  "anchor": "src/models/user.rb#method:User.save",
  "status": "resolved",
  "language": "ruby",
  "provider": "tree-sitter-ruby",
  "path": "src/models/user.rb",
  "kind": "method",
  "symbol": "User#save",
  "range": {
    "start": { "line": 12, "column": 2 },
    "end": { "line": 18, "column": 5 }
  },
  "selection": {
    "start": { "line": 12, "column": 2 },
    "end": { "line": 12, "column": 16 }
  },
  "candidates": []
}
```

`status` is one of:

| Status | Meaning |
|---|---|
| `resolved` | One definition. `range` and `selection` are present. |
| `file` | The symbol is unavailable; the file is the fallback. |
| `missing` | The path or symbol does not exist. |
| `ambiguous` | Several definitions. `candidates` lists them. |
| `unsupported` | The language has no symbol provider yet. |

The same command answers `sight symbols <path> --json` with a tree of declarations. The tree is the source for the symbol picker and for validating anchors before a story is written.

## Views

A view is a projection of the model. The protocol defines the view resource and the registry; the editor implements the renderer.

```toml
schema = 1
id = "flow"
layer = "visual"
type = "flow"
source = "map.toml"
options = { direction = "top_down" }
```

The v1 types are `flow`, `prose`, `walkthrough`, and `source`. `walkthrough`
is an opt-in narrative projection declared by `views/walkthrough.toml`; it
uses the feature's existing map order, beats, and anchors. Later types are
additive. An unknown type falls back to the default for its layer. See
[views](views.md).

## Diagnostics

Every tool returns the same diagnostic shape.

```json
{
  "v": 1,
  "errors": [
    {
      "code": "anchor.missing",
      "severity": "error",
      "message": "No symbol `User.save` in src/models/user.rb.",
      "path": ".sight/nodes/domain/user/node.toml",
      "range": { "start": { "line": 8, "column": 1 }, "end": { "line": 8, "column": 42 } },
      "fix": "Rename the symbol or set planned = true."
    }
  ],
  "warnings": []
}
```

- `code` is stable and documented. Tools match on it.
- `path` points at the file that must change, not the code file.
- `fix` is one sentence, imperative.
- Exit code is `0` for clean, `1` for errors, `2` for usage.

## Brief

`sight brief <feature>` emits the agent's task packet as Markdown. `--json` emits the same content as structured data: feature metadata, changed files, affected nodes, existing stories, the format contract, the narrative contract, and the exact files to write.

The brief is bounded. It carries the diff and the affected nodes, not the repository.

## Events

An event is one JSON object per line. It says what changed; the reader refetches the resource. See [live mode](live.md).

```json
{ "v": 1, "seq": 42, "type": "node.changed", "subject": "node:editor.buffer", "payload": { "path": ".sight/nodes/editor/buffer/node.toml" } }
```

The transport is not part of the protocol, because the envelope is what carries meaning and the channel is what carries bytes. Two transports are specified, and a reader may implement either.

| Transport | Shape | When |
|---|---|---|
| `stdio` | The reader starts the agent as a child and reads newline-delimited JSON from its stdout. | The reader owns the session. |
| `local` | The reader listens on a local socket; the writer sends one event per connection and exits. | The agent is already running elsewhere. |

A writer with no listener is not an error. `sight emit` exits 0 and does nothing, because a human not having the window open must never fail the agent.

An event is never the truth. A reader that misses one recovers by reading the bundle, at connect, on user intent, and on save.

## Conformance

A tool can implement the protocol at four levels:

| Level | Must do |
|---|---|
| Reader | Parse the bundle, validate it, render `flow`, `prose`, `walkthrough`, and `source`. |
| Resolver | Resolve anchors and list symbols for at least one language. |
| Live | Accept the event envelope on at least one transport, and read/write decision files. |
| Editor | Save stories and source atomically with conflict detection. |

A reader that cannot resolve symbols still works: every anchor falls back to the file.

## Versioning

- `schema = 1` is per resource. A reader rejects an unknown schema with a fix.
- `v = 1` is the protocol version on resolver, diagnostics, and events.
- Additive fields are minor. Removing or changing meaning is major and needs a migration.
- `sight migrate` is the only writer allowed to change schema versions.

## What this buys

- A VS Code extension can render the map without reimplementing Sight.
- A Zed extension can use the same anchors and decisions.
- A CI job can run `sight check --json` and annotate a PR.
- An agent can write the bundle from a 200-line contract and a diff.
- The app can change its UI without changing the model.

The protocol is the stable layer. The editor is a client.
