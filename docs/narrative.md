# Narrative Standard

A story is not documentation. It is the argument for why the code has this shape.

If a reader finishes a story and still cannot predict where a bug would come from, the story failed.

## The three shapes

### Node story

Answer three questions, in this order:

1. **What work happens here?** Concrete nouns and verbs. Name the input, the output, the side effect.
2. **What rule does it enforce?** The boundary it guards, the invariant it maintains, the failure it refuses.
3. **What breaks if it changes?** The caller, the data, the assumption downstream.

Present tense. 60–220 words. Two to four paragraphs.

### Feature story

Answer four questions:

1. **What was true before?** The world the change walked into.
2. **What pressure forced a decision?** The bug, constraint, or cost. Be specific.
3. **What did we choose, and what shape did it produce?** The trade-off, not the diff.
4. **What does it cost now?** The new invariant, the sharp edge, the thing to watch.

Past tense for what happened; present tense for what is now true. 250–550 words.

### Beat

One moment in the walkthrough. Start in the middle of the action. 90–260 words. A beat may be a single paragraph.

## Voice

- **Name real things.** `Workspace::load`, `map.toml`, 150 ms, `sight check`.
- **Prefer verbs to nominalizations.** "The loader refuses a partial index," not "The loader performs validation of the index."
- **Name the actor, then the verb, then the thing it acts on.** "The reader refetches the node," not "The node is refetched by the reader."
- **One idea per paragraph.** Two to five sentences.
- **No adjectives you cannot check.** "Robust", "seamless", and "comprehensive" describe nothing.
- **No throat-clearing.** Never open with "In this document", "This module is responsible for", or "It is important to note".
- **No bullet lists in prose.** If the material is genuinely a list, it belongs in TOML, not a story.
- **No headings in node stories.** Feature stories may use `##` for the four moves.

## Active voice, mechanically

Passive voice is not a matter of taste here. A passive sentence hides the actor, and the actor is the only part of a story a reader cannot recover from the code. "The mail is queued after the transaction commits" leaves the reader asking who queues it and who commits. The answer — the notifier queues it, we commit — is the whole content of the sentence, and the sentence threw it away.

The shape is fixed. Active: actor, verb, target. Passive: a form of *be* (`is`, `are`, `was`, `were`, `be`, `been`, `being`, `am`), then a past participle, and often `by` and the actor last, or no actor at all.

`sight check` looks for that shape. It carries a list of participles whose actor matters — `queued`, `sent`, `written`, `created`, `stored`, `built`, `dropped`, `told`, `taken`, `read`, `shown`, and the rest of the irregular ones, because a rule that only catches `-ed` misses half of English. It skips adverbs between the auxiliary and the participle, so "is quietly dropped" is still caught. A participle followed by `by` is an error; a participle with no actor at all is a warning, since some of those are legitimate states ("the file is gone").

Two rewrites that pass:

> The notifier queues the mail after we commit the transaction.

> The controller drops an empty row before the insert.

Some passives are not sentences. A heading is a label, and a table row is a fact; the checker skips both, and skips anything inside a code span or fence. Everything else is a sentence and gets the rule.

## Conditions are sentences

A `when` on an edge is read on the arrow, and it has to be the sentence a person would say out loud. `edge.when_voice` refuses a `when` that does not open with `When`, `If`, `Unless`, `Once`, or `While`, or that names nothing: "the team matches" matches what? "When the flow belongs to a team you are in" is a condition a reader can check against the code. It also gets the voice rule, because a condition is prose.

## The rewrite test

Bad:

> `WorkspaceLoader` is responsible for robustly loading the `.sight` directory and ensuring that all files are seamlessly validated. It leverages the schema module to provide a comprehensive view of the workspace.

Good:

> `Workspace::load` walks `.sight/` once, parses every TOML file, and refuses to return a partial index. A missing anchor does not abort the load; the anchor is marked broken and the map draws it in red. One broken link should never hide the rest of the workspace.

The second version names the function, the failure mode, and the decision. It can be checked against the code.

## Hard budgets

| File | Target | Hard max |
|---|---:|---:|
| Node story | 60–220 words | 250 |
| Beat | 90–260 words | 300 |
| Feature story | 250–550 words | 600 |

Budgets are configured in `workspace.toml`. A story that needs more room is usually two stories.

## Banned phrases

`sight check` fails on these, case-insensitive:

```text
is responsible for
ensures that
it is important to note
it's worth noting
in today's
under the hood
at its core
not just .* but
delve
leverage
utilize
robust
seamless
comprehensive
facilitates
orchestrates
empowers
crucial
pivotal
landscape
realm
testament
navigate the complexities
```

The list is deliberately blunt. It catches the most common LLM tics and forces a rewrite. Add project-specific tics to `[narrative] banned = [...]` in `workspace.toml`.

## Lint rules

`sight check` enforces:

- word budget per file;
- banned phrases;
- no bullet lists in stories;
- no `TODO`, `TBD`, or `Lorem ipsum`;
- every `[[link]]` resolves;
- node stories do not start with "This";
- a story does not open with a formula that could open any other document (error), and its first sentence does not restate its summary (warning);
- no passive construction around a verb whose actor matters (error with `by`, warning without);
- every `when` on an edge opens with `When`, `If`, `Unless`, `Once`, or `While` and names something (error);
- em-dash density under two per 100 words (warning);
- paragraphs under 120 words (warning).

## Not burying the lede

A story has one job on screen: tell a reader who is already looking at the box why the box is there. That reader has the summary, the kind, the anchors, and the children in front of them. The story is the first thing they read that is not a label, so the first sentence is the whole product.

Two checks follow from that, and neither is a style preference.

**A formula is an error.** `This module…`, `The purpose of this file is…`, `This component is responsible for…` — each of those sentences could open any other document in the repository. A sentence that survives being moved to a different file has not described this one. The reader pays a line of attention and learns nothing, and the line is the most valuable one in the file.

**Restating the summary is a warning.** The summary is rendered directly above the story. A first sentence with more than 60% word overlap with it is the same sentence twice, and the second copy has cost the reader the only line they were guaranteed to read.

The shape that passes both: the claim first, in the vocabulary of this system, naming something concrete — a function, a number, a failure. Evidence second. Cost last.

## Edge and session stories

An edge story has the same shape at 120 words. It answers what a label cannot: why these two and not the obvious third. Every edge may have one, not only the conditional ones — the arrow between two boxes is where the reason lives, and a `when` with no story behind it is a caption nobody explained.

A session story is the one narrative allowed headings, because it explains a sequence rather than a state. The four moves still apply inside it — what changed, why it went that way, what it cost, what is left — but the reader is walking a line, not looking at a box.

The lint cannot judge whether a story is *true*. That is the human review gate.

## Review gate

Before a feature moves to `review`:

1. Read the feature story aloud. If you stumble, rewrite.
2. For each changed file, find its anchor and node story. If it has none, either add one or explain why the file is incidental.
3. Ask: could a new contributor use this map and story to find the likely source of a bug in this change? If not, the story is not done.
4. Delete any sentence that only restates the code.

## What good looks like

- The first sentence makes a claim.
- The second sentence supplies the evidence.
- The last sentence names the cost.
- A reader can trace every claim to a node or an anchor.
- Nothing is explained that the code already says more precisely.
