# 0003 — The agent writes `.sight`, from a generated contract

**Status:** accepted · 2026-11-29

## Context

Asking an agent to "write documentation" produces slop. Asking it to "update `.sight`" only works if the format, the narrative standard, and the exact files to touch are unambiguous. A long prose spec will be skimmed. A schema alone will be guessed at.

## Decision

The agent is the producer. Sight is the consumer and validator.

- `sight spec` emits a single, compact `AGENTS.md` (or stdout) containing the contract: the tree, the schemas, the narrative rules, one complete worked example, and the validation command.
- `sight brief <feature>` emits the task: objective, changed files, affected nodes, existing stories, and the exact files to create or update.
- The agent writes `.sight` files in small steps, so live mode can show the map forming. The app never silently generates prose.
- When a choice blocks progress, the agent writes a decision file instead of guessing.
- The agent chooses the feature kind: `feature`, `bug`, `refactor`, `spike`, or `docs`, and writes the objective in `feature.toml`.
- `sight check --strict` is the gate. The agent must run it and fix errors before claiming the work is done.

## Shape of the contract

The contract is example-led, not essay-led. It contains, in order:

1. **What you are doing** — three sentences.
2. **The tree** — one annotated block.
3. **The core files** — node, node story, feature, map, feature story, decision when blocked.
4. **A complete example** — a real node and a real feature, copied from a fixture.
5. **Narrative rules** — the short list, not the full standard.
6. **The command** — `sight check --strict`.
7. **Failure examples** — the five most common errors and their fixes.

The full narrative standard stays in `docs/narrative.md`. The contract links to it but does not reproduce it.

## Why

- Agents perform best with a small set of rules plus a complete example to imitate.
- Generated contracts cannot drift from the schema.
- The brief carries the diff, so the agent does not have to rediscover what changed.
- A strict validator turns "did you document it?" into a pass/fail the agent can act on.

## Consequences

- We must build `sight spec` and `sight brief` before the first real agent run.
- The contract must fit in roughly 200 lines. If it grows, the format is too complicated.
- The agent must not write views or SVG. Views are projections; the model is the only source.
- The agent can still write bad prose that passes lint. Human review remains the final gate.
