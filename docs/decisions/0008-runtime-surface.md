# 0008 — The runtime surface: jobs, scripts, services, config, secrets, flags

**Status:** accepted · 2026-11-30

## Context

The model sees code. It does not see the things that act on the code from outside the call graph:

- A nightly job that rebuilds a cache. Nothing calls it. It runs at 03:00.
- A one-shot migration script that ran once in March and is now dead weight.
- An environment variable read in nine files and set in three places, one of which is a secret.
- A feature flag that gates a checkout path and was supposed to be removed last quarter.

These are the things that break production and the things that rot silently. A map that shows modules and calls but not the cron job that triggers them is a diagram of half a system. And when an agent introduces a flag, an env var, or a script, the most valuable thing it can do is *show its work*: say what the default is, who owns it, when it should die, and what happens if it is missing.

## Why these are one problem

They look unrelated, but they share two properties that the current model cannot express.

**Their identity is a name, not a symbol.** `DATABASE_URL` is not a function. `new_checkout` is not a class. The thing that must be stable is the string, because that string appears in code, in a deploy config, and in a vault. A line number is useless and a symbol lookup finds nothing.

**They reach the system from outside the call graph.** Nothing imports a cron job. A config does not call its readers; its readers call it. A flag does not depend on a module; it changes what that module does. Drawing them with the same arrow as a function call would be a lie about the topology, and a graph built on a lie is worse than no graph.

## Decision

Six node kinds, one new anchor kind, required facts, no tree change, and views chosen by topology.

### 1. Six kinds, in two families

| Family | Kind | Is |
|---|---|---|
| Runtime | `job` | Something that runs on a schedule or an event, with no caller in the code. |
| Runtime | `script` | Something a human runs, once or rarely, outside the build. |
| Runtime | `service` | An external system the code talks to: a database, a queue, a third-party API. |
| Declared | `config` | A named value that parameterizes the code: env var, config key, CLI flag. |
| Declared | `secret` | A config that must not be in the repository. |
| Declared | `flag` | A named switch that changes behaviour at runtime. |

Two families, because they fail differently. A runtime actor can fail to run, run twice, or run at the wrong time. A declared value can be missing, wrong, or leak. The checks are different, so the kinds are different.

### 2. One new anchor kind

```text
anchor   = path [ "#" kind ":" name ]
kind     = "class" | "function" | "method" | "type" | "variable" | "constant" | "field" | "module" | "decl"
```

`decl:` means a named key declared inside a file, resolved by a per-format rule rather than a grammar:

| Format | `decl:` resolves to |
|---|---|
| dotenv (`.env.example`) | the line assigning that key |
| TOML | the key path, e.g. `flags.new_checkout` |
| YAML | the key path, e.g. `on.schedule` |
| JSON | the key path |
| Kubernetes manifest | `metadata.name` of the named object |

A resolver that does not know a format returns `unsupported`. It does not guess. This is the same discipline as `function:` requiring a grammar: a claim either resolves to a range or it fails out loud.

The grammar did not grow a language. It grew one namespace.

### 3. Required facts, per kind

This is the part that makes "show your work" checkable instead of aspirational. A `job` without a trigger, or a `flag` without a removal date, is an error or a warning.

```toml
# nodes/ops/nightly/node.toml
schema = 1
id = "ops.nightly"
kind = "job"
title = "Nightly index rebuild"
summary = "Rebuilds the search index at 03:00 UTC and swaps it in atomically."

[[anchors]]
path = ".github/workflows/nightly.yml"
symbol = "decl:schedule"

[job]
trigger = "cron:0 3 * * *"
runs = "method:index.rebuild"
idempotent = true
timeout = "20m"
on_failure = "notify:#ops"
```

The full table is in [actors.md](../actors.md). The rule is: every field is one a reviewer would ask about, and none is decorative.

### 4. No tree change

The path is the id. That rule already permits any depth, so `nodes/ops/nightly/` is `ops.nightly` with `kind = "job"`. The domain map for `ops` lists the job, the script, and the service it owns. Nothing about the layout of `.sight/` changes.

This matters more than it looks. A new folder convention for "non-code things" would split the tree into two systems that must agree. One tree, one id rule, many kinds.

### 5. Views are chosen by topology

This is where the question stops being about kinds and becomes about the visual layer.

A flowchart answers "what connects to what." Config is not that shape. A config read in forty places has forty edges and tells you nothing; the useful question is "which modules read this key," which is a matrix. A job's useful question is "when does it run, relative to what," which is a timeline.

So:

- **Flow** gains three bands, derived from kind, with no new field: `job` and `script` above, code in the middle, `service` below. Band is a function of kind, so there is nothing to keep in sync.
- **Config, secrets, and flags are not boxes in the flow.** They are badges on the nodes they affect, and their own view is a matrix: rows are keys, columns are modules, a cell is a read site.
- **Jobs get a timeline**: what runs, in what order, with what overlap and what timeout.

The view registry was justified in [0006](0006-live-and-views.md) on the grounds that different questions need different projections. This is the first question that actually needs it, and it needs two of the three planned types.

### 6. Coverage rules, so nothing hides

A kind nobody is forced to use is a kind nobody uses. Five checks make the surface visible:

| Check | Severity |
|---|---|
| A changed file reads an env var with no `config` node | warning |
| A `secret` node anchors at a file that is not a template or a schema | error |
| A `flag` node's `remove_by` is in the past | warning |
| A `script` node with `run_once = true` and `ran_on` older than 90 days | warning |
| A feature adds a runtime or declared node and its story does not link it | error |

The second rule exists because the cheapest way to make an anchor resolve is to commit the secret. The check makes that path fail.

The fifth rule is the cheapest possible enforcement of prose: one link, one line of validation, and the narrative has to acknowledge that the change touched the runtime surface.

## Why not tags on `module`

A tag is optional by construction. "A job must declare a trigger" cannot be enforced on a node that might be a module. A kind is a discriminator, and a discriminator is what lets each schema stay small: four required fields on six kinds is smaller than fifteen optional fields on one.

## Consequences

- `docs/actors.md` is the reference for kinds, facts, anchors, and checks.
- The anchor grammar gains `decl:`; the resolver gains per-format key resolution and an `unsupported` status.
- `docs/views.md` gains `matrix` and `timeline`, and `flow` gains bands.
- Three edge kinds: `triggers`, `gates`, `parameterizes`. They must be added to `[vocabulary] edge_kinds`.
- The agent contract gains a section: introducing a flag, a secret, an env var, a job, or a script is a node, not a line buried in code.
- `sight check` gains five rules.

## What would change this decision

If the matrix view turns out to be unreadable past twenty keys, the answer is a filter by feature, not a different model. If `decl:` resolution proves unreliable for YAML, that format drops to file-level anchors and the check degrades to "this file declares the key, go look" — still honest, just less precise.
