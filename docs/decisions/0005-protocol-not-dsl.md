# 0005 — A protocol, not a DSL

**Status:** accepted · 2026-11-29

## Context

The format has to connect three things: architecture, narrative, and code primitives. It also has to work in more than one editor. A custom DSL looks attractive because Mermaid has one and because `map.toml` is verbose.

But the artifact is not a diagram. It is a graph of facts, prose, and anchors. A DSL would make one projection shorter while making the model harder to read, parse, and extend.

## Decision

Define the **Sight Protocol** instead of a custom language.

- Authoring stays TOML for facts and Markdown for prose.
- Anchors get a typed grammar: `path#kind:Symbol`.
- The protocol defines resources, resolver responses, diagnostics, views, briefs, and events.
- `sight` is the reference implementation. The app is the first client.
- A compact authoring syntax may be added later as a front-end that compiles to this model.

## Why

- A protocol can be implemented by VS Code, Zed, Neovim, or CI without embedding our parser.
- TOML and Markdown are already understood by agents, editors, and git.
- The visual layer is one projection of the model, not the model itself. Multiple visual and narrative view types become possible without changing the files.
- The anchor grammar is the only new syntax, and it is deliberately small: no control flow, no expressions, no evaluator.

## Consequences

- `map.toml` remains verbose. We accept it until dogfooding proves the cost.
- The protocol must be versioned and documented as carefully as a language.
- Every view type needs a schema and a fallback.
- If a DSL is added, it must round-trip to the same model and keep a plain-file escape hatch.
- The test is interoperability: a second editor can render the map and resolve an anchor without linking our UI.
