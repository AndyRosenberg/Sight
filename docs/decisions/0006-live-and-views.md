# 0006 — Live mode and multiple view types

**Status:** accepted · 2026-11-29

## Context

A finished diff is a post-mortem. The moment that matters is while the agent is still choosing a shape. At that point the human needs to see the system forming and answer the questions that block it.

The visual layer also cannot be one fixed diagram. A flowchart answers "what connects to what?" A timeline answers "what happened in what order?" A matrix answers "where is the coupling?" The narrative layer has the same problem: a story, a decision log, and a walkthrough are different readings of the same material.

## Decision

Make the visual layer the default entry point, with a view registry.

- v1 ships `flow` (visual), `prose` (narrative), `walkthrough` (narrative), and `source` (code). See [0021](0021-a-walkthrough-is-a-view.md) for the declared walkthrough default and prose fallback.
- A view is an optional TOML file that names a registered type and a source.
- Adding a view type changes the renderer, not the model.
- Live mode consumes the event envelope over a local socket and refetches the affected resource. See [0007](0007-event-transport.md) for the transport, which replaced the `sight watch` process.
- A blocking choice is a decision file. The agent opens it; the human closes it in the app.

## Why

- The human can steer the shape before the wrong boundary hardens.
- A view registry keeps the model stable while the UI grows.
- Decision files are reviewable, durable, and readable by any editor.
- Events are notifications. Files remain the truth, so a dropped stream cannot corrupt the workspace.

## Consequences

- The app needs a view registry and a default per layer.
- Unknown view types must fall back, not fail the workspace.
- Live mode adds event coalescing, a status strip, and decision UI.
- The protocol must specify views and events, not only the file tree.
- Every new view type needs a schema and a test that it does not invent facts.
