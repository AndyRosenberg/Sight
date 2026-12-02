# 14. A session is a folder pinned to a commit

Status: accepted
Date: 2026-12-01

## The question

A diff says what changed. A commit message says why, once, badly. Neither says how the work got from one shape to the other, which is exactly what a person needs when they return to a branch they did not write — or when an agent asks "what have we already tried".

Live mode needs the same thing before it can exist: there has to be a name for "the episode happening now".

## Options

**Nothing; rely on git.** Branch names and commit ranges are already there. But a branch is a place to keep work, not an episode of thinking, and the two do not line up: one branch holds ten sessions, one session touches three branches.

**A log the agent appends to.** Every write is recorded. This needs a daemon, or polling, or a watcher — all three rejected in [0007](0007-event-transport.md) — and it produces a transcript, not a story.

**A folder with a story and one commit hash.** `sessions/<NNN-slug>/session.toml` holds `status`, `base`, and who was working; `story.md` holds how it went; `beats/` holds the moments where direction changed.

## Decision

The third, and the load-bearing field is `base`.

Scoping is `git diff <base>`. Nothing records which files the session touched, so nothing can disagree with the repository, and there is no bookkeeping to forget. A session that guesses where it began cannot answer what it changed, so the hash is read from git at the moment the session starts.

At most one session may be `active`, because "what is this change part of" has one answer. A closed session with no story is a warning, because a session without a story is a branch name.

Sessions are the only narrative allowed headings. A node story explains a state and headings turn it into documentation; a session explains a sequence, and a sequence has a shape — what changed, why it went that way, what is left.

## Consequences

`sight session start` writes one folder and one hash. That is cheap enough that an agent starts one without being asked, which is the only way the primitive survives contact with real work.

The session scope is a file list, not yet a filter on the map. `sight session diff` prints it; drawing it is the diff overlay that [roadmap](../roadmap.md) already schedules, and it now has a source of truth instead of a guess.
