# 0002 — Sight is a full editor

**Status:** accepted · 2026-11-29

## Context

The first plan treated code as read-only and handed editing to an external IDE. That keeps Sight small, but it breaks the loop the product is for: read the map, read the story, change the code or the story, tell the agent what changed.

## Decision

Sight edits both code and narrative in place.

- Code editing is first-class: buffers, selections, undo, save, conflict detection, multi-cursor, search, tabs, splits.
- Narrative editing is first-class: story and beat files open in the same editor, with live lint.
- The agent is a participant, not a separate app. The editor can build a context packet from the current selection, subject, and diff, send it to an agent, and review the returned patch.
- The map and story are not a read-only side panel. They are views over the same workspace the editor writes.

## Why

- Understanding and changing are the same activity. A read-only map sends the developer back to another tool at the exact moment they have a question.
- Narrative edits need the same care as code edits: history, diff, validation.
- The agent loop is more useful when the human can point at a line, a node, or a story and say "this is wrong".

## Consequences

- The editor surface grows: buffer model, view, keymap, language services, save protocol, conflict handling.
- We must choose an editor core. CodeMirror 6 is the base; Zed and VS Code are references for behavior, not dependencies.
- Language support becomes a real roadmap item, not a nice-to-have.
- The app can no longer be described as "not an IDE". It is an editor with a map and a narrative layer. It still does not aim to replace a debugger or a full IDE toolchain on day one.
