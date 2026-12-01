# Is This Sound?

Structurally, yes. Experientially, not yet proven. The format can be validated. The experience depends on two things a validator cannot check: whether the stories are good, and whether the map stays readable as a codebase grows.

This document separates what is sound by construction from what needs evidence.

## Sound by construction

- **Files, not a service.** No database, no sync, no hidden state. If the app disappears, the understanding is still in the repository.
- **Symbol anchors.** `path#kind:Symbol` survives line drift. A broken anchor is visible instead of silently wrong.
- **One contract.** The app, the CLI, and the agent read the same schema and run the same validation.
- **Bounded context.** The brief carries the diff and the affected nodes, not the repository. That limits cost and improves the answer.
- **Reviewable patches.** The agent proposes; the human approves. A rejected hunk leaves the buffer untouched.
- **Push, not poll.** The writer announces a change over a local socket; the reader refetches. There is no watcher and no timer, so there is no silent failure mode where the app is quietly stale.
- **Events are optional.** A missing app never blocks the agent, and a missed event never corrupts the view. Correctness rests on reading files at connect, on focus, and on save.
- **Feature-scoped maps.** The default view is one change, not the whole graph. That is the difference between an argument and a hairball.

## Unproven

| Assumption | Why it might fail | Evidence needed |
|---|---|---|
| Agents can write good stories from a short contract | They imitate the example but miss the actual tension | Lint pass rate, human review scores on 20 real changes |
| Stories stay current | Developers skip them when the diff is small | Coverage on 10 consecutive PRs; stale-anchor rate |
| A 20–30 node map is readable | Edges multiply and the canvas becomes a hairball | Time-to-risk on real features; edge count per map |
| The whole application stays legible at any size | Coarsening hides the one domain that mattered; the density budget is a guess | Time-to-answer "what touches what" at 30, 300 and 5,000 nodes, against a `dsm` |
| The pipeline is flat in model size | A stage stays O(model) and only shows up on a large repo | First-frame time at 30, 300, 5,000, 20,000 nodes; the ratio should be near one |
| Live mode helps rather than distracts | Events are noisy; the human watches a flicker instead of the shape | Decision latency; subjective focus in 5 sessions |
| An agent remembers to emit | It writes with its own tools and never calls `sight emit` | Share of live sessions with a complete event trail; staleness after a focus refresh |
| Multiple views share one model | Each view grows its own fields and drifts | Schema diff between views; second view built without model changes |
| The runtime surface stays current | Agents document the code and skip the flag, the env var, and the cron job | Env reads without a `config` node; age of flags past `remove_by`; jobs with no `on_failure` |
| A second editor can implement the protocol | The protocol hides assumptions in our UI | A VS Code or Neovim reader renders the map and resolves one anchor |
| Symbol extraction works across 15 languages | Grammars disagree; macros and generated code break ranges | Anchor resolution rate per language on real repos |
| Multi-window editing is pleasant | Dirty buffers, stale windows, focus loss | A week of dogfooding; restore tests |
| The agent patch loop is faster than a chat box | Patch conflicts and approval friction | Time from selection to accepted edit vs. copy-paste |
| The narrative replaces comments | Some code needs a local warning, not a story | Count of comments that cannot move to `.sight` |

## Experiments

Run these before widening the product.

1. **Ten changes, one repo.** For ten real commits, have an agent write the feature folder from `sight brief`. Measure: lint pass on first try, human edits per story, coverage of changed files.
2. **Three readers.** Give the same feature to three developers who did not write it. Measure: time to name the riskiest node, time to find the symbol, confidence rating.
3. **Thirty-node map.** Build one domain map at 30 nodes. Measure: time to author, time to answer a dependency question, edge count where readability breaks.
4. **Anchor drift.** Rename ten symbols across five languages. Measure: how many anchors resolve, how many need a human, how many silently point at the wrong place.
5. **Agent round-trip.** Compare a patch-review loop against copy-paste into a chat. Measure: wall-clock time and number of rejected hunks.
6. **Live session.** Build one feature with the visual layer open. Measure: time to answer a blocking decision, number of interruptions that helped, number that distracted.
7. **Second client.** Write a 200-line reader in another editor that renders `flow` and resolves one anchor. Measure: how much of the protocol was underspecified.
8. **Scale, four sizes.** Build the same system at 30, 300, 5,000 and 20,000 nodes. Measure: first frame, layout time, incremental update, and whether the default level is the one a human would pick. The last number is the one that calibrates the density budget.
9. **Silent agent.** Run a live session with the app open, then repeat it with the app closed for the first half. Measure: whether the agent ever fails because nobody was listening, and how much the map is missing after one focus refresh.

## The enjoyment test

Agentic engineering is unpleasant when the human becomes a spectator. Sight should remove the three frictions that create that feeling:

- **Reconstructing the shape** — the map and story do it before the diff.
- **Copying context** — the editor builds the packet from the selection and subject.
- **Policing comments** — the narrative lives in `.sight`, and the lint enforces it.

If the human still has to draw the diagram, paste the context, or clean up the prose, the product has failed regardless of how sound the format is.

## Verdict

The format is sound enough to build on. The experience is not yet proven. The risk is not the file tree; it is whether the stories are worth reading, whether the map earns its edges, and whether live mode helps a human steer instead of watching a log.

Build the smallest loop, dogfood it on Sight in live mode, and let the experiments decide what to widen. The protocol is the part most likely to survive; the views are the part most likely to change.
