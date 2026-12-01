# The Runtime Surface

Code is not the whole system. A nightly job, a migration script, an environment variable, a secret, and a feature flag all change what the software does, and none of them is a function you can call.

This document is the reference for how Sight models them.

## The test

A thing belongs on the runtime surface if both are true:

1. It runs or configures without a caller in the code.
2. Getting it wrong is invisible in the diff.

If it has a caller, it is a `module` or a `function`. If a mistake shows up in a code review, it is code.

## Kinds

### Runtime actors

| Kind | Identity | Example |
|---|---|---|
| `job` | the schedule or event that starts it | nightly rebuild, queue consumer, webhook handler |
| `script` | the command a human types | `scripts/backfill.py`, a one-off migration |
| `service` | the endpoint it is reached at | Postgres, S3, Stripe, an internal RPC |

### Declared values

| Kind | Identity | Example |
|---|---|---|
| `config` | the key name | `DATABASE_URL`, `LOG_LEVEL` |
| `secret` | the key name | `STRIPE_SECRET_KEY`, `JWT_SIGNING_KEY` |
| `flag` | the flag key | `new_checkout`, `bulk_import_v2` |

A `secret` is a `config` with three extra obligations: it is stored elsewhere, it rotates, and it must never appear in the repository. That is enough to make it its own kind, because the checks are different.

## Required facts

Every field below is one a reviewer would ask about. None is decorative.

### `job`

```toml
[job]
trigger = "cron:0 3 * * *"     # cron:<expr> | event:<name> | manual
runs = "index.rebuild"         # a node id; the map must have a matching `triggers` edge
idempotent = true              # safe to run twice?
timeout = "20m"
on_failure = "notify:#ops"     # what happens when it fails
```

### `script`

```toml
[script]
purpose = "Backfill the 2026-03 schema split."
invocation = "mise run backfill-2026-03"
run_once = true
ran_on = 2026-03-14            # absent if it has not run
safe_to_rerun = false
delete_after = 2026-06-14      # the date it stops being useful
```

`runs` names a node id, not a file path, because the map already draws the edge and the two must agree. The validator fails a `job` whose `runs` names no node.

A `script` with `run_once = true` and a `ran_on` older than 90 days is a warning. Dead scripts are the most common form of undocumented behaviour, and the only cure is a date.

### `service`

```toml
[service]
kind = "postgres"              # postgres | redis | s3 | http | queue | smtp
endpoint_from = "config:DATABASE_URL"
failure_mode = "Reads fail; writes queue and retry."
```

### `config`

```toml
[config]
name = "DATABASE_URL"
required = true
default = ""                   # empty means no default
scope = "runtime"              # build | runtime | test
```

### `secret`

```toml
[secret]
name = "STRIPE_SECRET_KEY"
stored_in = "1password:Engineering/Stripe"
rotation = "annual"
owner = "payments"
```

A `secret` node must not carry a value, a default, or a length. Only where it lives and who owns it.

### `flag`

```toml
[flag]
key = "new_checkout"
default = false
owner = "checkout"
remove_by = 2027-01-31         # a date, not "later"
kill_switch = true             # can it be turned off without a deploy?
```

## Anchors

A runtime or declared node anchors at its declaration, not at its usage.

| Kind | Anchor |
|---|---|
| `job` | `path#decl:schedule` in the workflow, timer, or manifest |
| `script` | `path#function:main` if it has one, else `path` |
| `service` | `path#decl:<name>` in the config that names it, or the client module |
| `config` | `path#decl:DATABASE_URL` in `.env.example`, the schema, or the config struct |
| `secret` | `path#decl:STRIPE_SECRET_KEY` in a template or a schema, never a real `.env` |
| `flag` | `path#decl:new_checkout` in the flag definition |

The rule is that an anchor must prove the thing exists. A template proves the key is expected. A schema proves the key is allowed. A real `.env` proves someone leaked a secret, and the check refuses it.

## Edges

Three kinds, because these reach the system differently from a call.

| Edge | From | To | Reads as |
|---|---|---|---|
| `triggers` | `job`, `script` | `module`, `function` | runs this |
| `gates` | `flag` | `module`, `function` | changes what this does |
| `parameterizes` | `config`, `secret` | `module`, `function` | is read by this |

A `service` uses the existing `calls` edge in the other direction: the module calls the service.

## Views

| Question | View | Why |
|---|---|---|
| What triggers what, and what sits outside? | `flow`, with bands | Band is derived from kind: runtime above, code in the middle, services below. |
| Which modules read this key? | `matrix` | Forty edges are a hairball; a grid is an answer. |
| When do things run, and what overlaps? | `timeline` | Cron is a schedule, not a graph. |

Config, secrets, and flags are not drawn as boxes in `flow`. They appear as a badge on each node they affect, and clicking the badge opens the matrix filtered to that key. Drawing them as boxes would put forty edges on one node and call it architecture.

Band is a function of kind, so the visual layer needs no new field and nothing to keep in sync.

## Checks

| Check | Severity | Fix |
|---|---|---|
| A changed file reads an env var with no `config` node | warning | Add the node, or add the name to `[vocabulary] ignored_env`. |
| A `secret` anchors at a file that is not a template or schema | error | Move the anchor to the template. |
| A `flag` `remove_by` is in the past | warning | Remove the flag, or move the date with a reason. |
| A `script` ran more than 90 days ago and says `run_once` | warning | Delete it, or set `delete_after`. |
| A feature adds a runtime or declared node and its story does not link it | error | One sentence in the story. |
| A `job` or `flag` node is missing a required fact | error | Fill the table above. |

## Show your work

When an agent introduces one of these, the change is not finished at the code. The contract is:

1. **Create the node** under the domain that owns it. `nodes/payments/flags/new-checkout/` with `kind = "flag"`.
2. **Anchor the declaration**, not the usage: the flag definition file, the `.env.example` key, the workflow's `on.schedule`.
3. **Fill the required facts.** A flag without `remove_by` fails the check.
4. **Add the edge** that shows how it reaches the code: `gates`, `triggers`, or `parameterizes`.
5. **Link it from the feature story.** One sentence: what it does, what the default is, when it goes away.

Steps 1 through 4 are mechanical and validated. Step 5 is one link, also validated. That is what "showing your work" means here: not a paragraph of assurance in a chat, but a node with a schema that a reviewer can disagree with.

## Worked example

An agent adds a flag that gates a new checkout path.

```text
.sight/nodes/payments/flags/new-checkout/
├── node.toml
└── story.md
```

```toml
schema = 1
id = "payments.flags.new-checkout"
kind = "flag"
title = "New checkout"
summary = "Routes eligible carts through the new checkout before it becomes the only one."
tags = ["checkout", "rollout"]

[[anchors]]
path = "src/checkout/flags.rs"
symbol = "decl:new_checkout"

[flag]
key = "new_checkout"
default = false
owner = "checkout"
remove_by = 2027-01-31
kill_switch = true
```

The feature map gains the node and one edge:

```toml
[[edges]]
from = "payments.flags.new-checkout"
to = "checkout.route"
kind = "gates"
state = "added"
```

The feature story gains one sentence with a `[[payments.flags.new-checkout]]` link, which the validator requires because the map now contains a `flag`.

The reviewer can now answer the four questions that matter without reading the diff: what turns it on, who owns it, when it dies, and how to kill it.

## What not to do

- Do not create a node per read site. One `config` node per name; reads are edges.
- Do not create a `script` node for every file in `scripts/`. A script earns a node when it changes state outside the repository.
- Do not model a library as a `service`. A library is a dependency; a service is a process with an endpoint and a failure mode.
- Do not put a secret's value, shape, or length in the bundle.
- Do not invent a `job` to explain a build step. CI steps are build configuration, not runtime surface.
