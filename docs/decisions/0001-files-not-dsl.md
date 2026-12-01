# 0001 — Files, not a custom DSL (for now)

**Status:** accepted, amended by [0005](0005-protocol-not-dsl.md) · 2026-11-29

## Context

Sight needs a format that three readers can use equally well: a human browsing the repo, an agent writing the files, and the app parsing them. A custom DSL could make maps more compact, but it would also add a grammar that agents can get wrong and a parser we have to maintain.

## Decision

Use TOML for facts and Markdown for prose. Do not invent a new grammar for v1.

- Node, feature, map, and layout data are TOML.
- Stories and beats are Markdown.
- The "DSL" is a **strict convention over a small subset of both**, enforced by `sight check`.
- Inline links use `[[node.id]]` and `[[feature.id]]` inside Markdown.
- The agent contract is generated from the schema, not hand-maintained.

## Why

- Agents already write TOML and Markdown well. A new grammar increases hallucinated syntax.
- Standard parsers, formatters, syntax highlighting, and git diffs work today.
- Files stay readable without the app. A DSL would need a viewer to be pleasant.
- Validation gives us the safety a grammar would give us, with better error messages.

## Consequences

- `map.toml` is verbose: arrays of tables for nodes and edges.
- We accept the verbosity for now. The first candidate for a DSL is the map, not the prose.
- Revisit when a 30-node map takes more than two minutes to write by hand or when agents make repeated structural errors that a grammar would prevent.
- If we do add a map DSL, it must compile to the same in-memory graph and keep a TOML escape hatch.
