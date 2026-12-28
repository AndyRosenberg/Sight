# 0021 — A walkthrough is an opt-in narrative view

**Status:** accepted · 2026-12-27

## Context

A feature already has a map, beats, stories, and anchors. A reader should be
able to follow that material in the order a person would read it, without the
app inventing a second narrative or making every feature open as a guided
tour.

The first implementation exposed a walkthrough for every feature. That made
the UI convenient but the protocol unclear: agents did not know whether to
write a view, what its source was, or how a live update should be emitted.

## Decision

A walkthrough is an opt-in narrative view declared by
`views/walkthrough.toml` with `layer = "narrative"`, `type = "walkthrough"`,
and `source = "map.toml"`.

Its reading order is the feature map's `[[nodes]]` order. A beat appears once,
at the first node that names it. Nodes without a beat remain as code stops.
The current step is the selected node, so the map, URL, and reading pane stay
in sync. Full node stories and connection details are read through the
existing detail APIs when the reader opens them.

A declared walkthrough is the feature's default narrative reading. `prose`
remains the fallback when no walkthrough is declared, and an explicit pane
link can still choose prose. A feature without the declaration has no
walkthrough tab and no walkthrough payload.

A walkthrough update uses `walkthrough.updated` with subject
`feature:<feature-id>` and an optional changed-file payload. The event is a
notification only. The reader refetches the feature and opens its declared
walkthrough from the files on disk. This explicit request may move the reader
to the named feature; ordinary feature events still do not steal their place.

## Why

- The view is a projection, not a second source of truth.
- Agents can write the same TOML, Markdown, and anchors they already write.
- A feature can choose prose by omitting the declaration or by using an
  explicit prose link.
- Live updates have a defined subject and never become state.

## Consequences

- The checker recognizes `walkthrough` as a registered view type.
- The feature API returns declared views and an empty walkthrough when the
  view is not declared.
- The app opens the walkthrough by default for a declared view and offers its
  tab only for that view.
- Every new view type still needs a schema and a test that it does not invent
  facts.

## What would change this decision

A need for a different ordering source, a different default narrative view,
or a requirement to push walkthrough state instead of refetching it.
