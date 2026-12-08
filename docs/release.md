# When This Can Be Tagged

A tag is a promise about what will not change. This document is the checklist that decides whether the promise is honest, and the list of what a version number here actually covers.

## What a version covers

Three things ship together and only one of them is code: the **format** (`.sight/` files), the **protocol** (the API any editor implements), and the **app** (the window in this repository). The format and the protocol are the promise; the app is the reference client. So the version number follows the format, and the app says `0.x` alongside it.

Nothing is tagged while the format still moves, because a bundle written today has to open in a year. That is the whole point of files over a database.

## 0.1 — "someone else can run it"

The bar is a stranger cloning the repository and reaching a working map without asking a question. Concretely:

- [x] `npm install && npm run tauri dev` opens a window with the folder picker.
- [x] `sight check` on this repository: zero errors, zero warnings.
- [x] `sight install` puts the binary on `PATH` without editing a shell profile.
- [x] The three layers are reachable: map, story, source.
- [x] Navigation has back, forward, up, and a breadcrumb, and the URL is the subject.
- [x] `cargo test --workspace` green.
- [x] The window opens on a bundle with 0 nodes without crashing, and every API door returns an empty answer rather than an error. `a_bundle_with_no_nodes_still_answers_every_question` is the test.
- [x] `README.md` screenshots are current.
- [x] The code pane is an editor: it opens at the anchor, saves with a fingerprint, and refuses a save when the file moved under it.
- [x] The reading pane resizes, and the code tab follows the selection even while it is hidden.
- [x] A release binary is built for macOS, Windows, and Linux by CI, not by hand, and a checksum file is attached to the release.
- [x] A macOS download opens on a machine that has never seen it. The bundle is signed locally, so Gatekeeper offers "Open Anyway" instead of reporting the app as damaged.

## 0.2 — "an agent can work with it"

The bar is an agent that has never seen Sight reading `docs/agent-spec.md` and producing a bundle that passes `check` on the first try.

- [x] The spec is one file, written for a reader with no context.
- [x] `sight brief --feature` gives an agent its objective, its nodes, its edges, and the rules.
- [x] `sight new feature` scaffolds a folder the agent fills in.
- [x] Every rule in the checker has a line in the spec, and every line in the spec has a rule. The test asserts more than equal length: it reads the checker's own source and the table in the spec, and fails when either names a code the other does not.
- [x] An example bundle that is not this repository, so the spec is not secretly about this repository. `examples/ledger/` is a small Python program with a bundle that passes `sight check` with no errors and no warnings, and CI runs the same checker on it.

## 0.3 — "the map is true"

The bar is that the drawing can be trusted when it is inconvenient.

- [x] Levels coarsen by id depth and lift edges.
- [x] `sight check` refuses a story that opens with a formula or repeats its summary.
- [ ] Anchors resolve through a real parser for Rust and TypeScript, not a substring search.
- [ ] Coverage: `sight check --coverage` fails a feature whose narrative does not describe its diff.
- [ ] The diff overlay draws a session's `git diff <base>` on the map.

## What is explicitly not in 1.0

The timeline view and LSP-backed intelligence are post-1.0. A 1.0 that reads a bundle correctly and refuses to lie is worth more than a 1.0 that guesses.

Editing is in 1.0, because reading a story and being unable to fix the code it describes is the moment the tool stops being an editor. The editor writes one file at a time and refuses a stale write; it does not refactor, rename across files, or run a formatter. Those need a project graph the app does not have yet.

## The tag

`v0.1.0` when every box in 0.1 is ticked. The format is at `schema = 1` from that tag and does not change without a `sight migrate`, which is itself reviewed like code.

A patch release may add an optional key or an optional file. `v0.1.1` added `[walk]` to `workspace.toml` and `feature.toml`, and taught the loader to read the `started_unix` that the app had been writing all along. Both are additive: a bundle written for 0.1.0 opens in 0.1.1 unchanged, and one written for 0.1.1 opens in 0.1.0 with a warning naming the key the older version does not read. `schema` stays at 1, because nothing that was valid became invalid.

`v0.1.2` added no key and no file at all. A feature's map was always the list of parts its story is about; the app only now reads it as that, so an old bundle gains the reading without an edit.

`v0.3.0` added no key and no file that a bundle must carry. A socket appears in `.sight/run/` while a window is open, and it is not part of the bundle: `sight check` does not read that folder and `.gitignore` already ignores `*.sock`. A bundle written for 0.1.0 opens in 0.3.0 unchanged; what changed is that a window can now hear about an edit instead of being reopened, which is a fact about the app and not about the format.

`v0.2.0` changed no key and no file either. The flow stopped being a ranking and became a nesting; `0.2.5` flattened that nesting into a flowchart, and the walk learned a direction in between. None of it is a fact about a bundle: the layout is a reading, and 0.2.5 reads the same facts as a flowchart. A bundle written for 0.1.0 opens in 0.2.0 and draws differently, because the layout is a reading of the same facts, not a fact itself. What did change is what an agent is promised: the spec now names every rule the checker enforces, in both directions, and there is a bundle to copy that is not this repository.
