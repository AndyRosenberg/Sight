<p align="center">
  <img src="docs/images/logo.png" width="96" alt="Sight: an eye drawn in ink and rust on a warm paper tile" />
</p>

# Sight

See the shape of the code before you read it.

Sight is a desktop workspace for understanding a codebase at three layers: a visual map of the system, the story of why it is shaped that way, and the source itself. The map is the front door. Narratives live in `.sight/` as plain files beside the code — not as comments inside it. While an agent works, the map updates live and decisions surface as files.

Status: `0.3.0`, and it runs. The desktop app opens a repository, draws the system as one flowchart — rows of steps joined by arrows, starting wherever a story starts — lists every story the bundle tells and lights the one you pick, and drills from a box to its story to the code underneath, where you can edit and save, and the app refuses to overwrite a file that moved while you were reading it. Opening a box takes the view with it, and a running agent can make the map move without anyone touching the window.

## What it looks like

The map is a flowchart. A row is a step; an arrow is a relation; nothing is drawn inside anything else. A box's row is how far the arrow is from the start, counted forward, so the start is always the top row and the whole path from a user's click to the database is one downward read. Each box carries what that part _does_, not only its name. Colour is the domain. A dashed arrow carries a condition, and the pill on it says the condition in a sentence.

![The whole system as a flow](docs/images/map.png)

The same arrows read from either end, and which end you want is a fact about your question rather than about the code. Top-down starts at what a person experiences — the click, the request, the keystroke — and follows the arrows to the result. Bottom-up starts at the work and follows them the other way. It is a parameter of the request, not a switch: `?direction=bottom_up`, or `sight view flow --direction bottom_up`. Boxes the flow cannot reach stay on the page, dimmed, because a flow that deletes the rest teaches a reader the system is smaller than it is.

![The same system read from the inside out](docs/images/directions.png)

A bundle usually tells more than one story, and the header names the one you are reading. Picking another lights the parts it is about and leaves the rest of the system on the page at a lower weight — dimmed, never hidden. With no story picked, the map is the whole system: every box lit, no change marked. A change only exists relative to a story, so nothing claims to be new until you choose one.

![The header lists the stories, and the chosen one lights its cast](docs/images/stories.png)

Click a box and its story opens beside the map. The story says why the shape is that shape; the anchors at the bottom are the files that make it true.

![A story beside its map](docs/images/story.png)

Click an anchor and the code opens at the symbol, not at line one. The verbs stay off the arrows until you hover one, because a page of words competes with the boxes for the same attention. `⌘S` saves. If an agent rewrote the file while you were reading it, the save is refused and `reload` is offered instead.

![The code pane, open at an anchor](docs/images/code.png)

Going somewhere moves the picture rather than cutting to it: opening a domain, following a link out of a story, or landing on a filter hit pans the view to that box, and the box you asked for gets the middle of the pane. The zoom does not change, because a picture that re-scales under a click loses the place the reader was keeping. Any pan or wheel cancels the move, since the reader's hand outranks the animation.

While an agent works, the map keeps up without a reload. `sight emit node.changed --subject node:web` writes one line to a local socket, and the window re-reads what it is showing. Files are the truth and events are only notifications: nothing in the app waits for an event, so a dropped line costs a stale picture and never a wrong one, and there is no watcher and no timer anywhere in it.

## Download it

Builds for macOS, Windows, and Linux are on the [releases page](https://github.com/AndyRosenberg/Sight/releases). The app carries the command line inside it, so one install gives you both: open the app once and press **Add it** in the empty window, and `sight` works in a terminal.

The macOS build is signed on the machine that built it rather than by Apple, because there is no developer account behind this project. The first time you open it, Gatekeeper says it cannot check the app for malicious software and offers **Open Anyway** in System Settings → Privacy & Security. That prompt is the honest one. A signature is present, which is why the app is not called damaged.

## Run it

Requires [mise](https://mise.jdx.dev), Node 24, and a Rust toolchain.

```sh
mise install
npm install
npm run tauri dev        # the desktop app
```

The app opens on a folder picker. Choose a repository that already has a `.sight/` bundle — this one does, so you can open Sight itself and read the map of Sight. If the folder has no bundle, the app offers to write the smallest one that opens.

The same program has a command line:

```sh
cargo build --release
./target/release/sight install     # puts `sight` on your PATH
sight check .                      # validate a bundle
sight serve .                      # the same answers over HTTP, for a browser
sight app .                        # open the window on this folder
sight brief                        # Markdown for a coding agent
sight emit node.changed --subject node:web   # tell an open window what changed
```

`npm run tauri build` produces the app bundle with the command line inside it, so a person who installs the app can type `sight` in a terminal.

## What is here

- [Execution plan](PLAN.md) and [roadmap](docs/roadmap.md) — what is built, what is next.
- [Product](docs/product.md) — the problem, the experience, the principles.
- [The Sight Protocol](docs/protocol.md) — resources, anchors, resolver, views, diagnostics, events.
- [Views](docs/views.md) — visual and narrative view types, one model.
- [Levels](docs/levels.md) — the same whole system, told shorter or told longer.
- [Selection](docs/selection.md) — selectors: scope, facets, radius, limit.
- [Scale](docs/scale.md) — the viewport-shaped pipeline, index, renderer, budgets.
- [Live mode](docs/live.md) — watch the agent build and answer decisions.
- [File format](docs/format.md) — the `.sight/` tree and every schema.
- [The runtime surface](docs/actors.md) — jobs, scripts, services, config, secrets, flags.
- [Narrative standard](docs/narrative.md) — how to write a story that is not slop.
- [The Sight standard](docs/standard.md) — the invariants that make the format a standard.
- [Is this sound?](docs/soundness.md) — what is proven, what is not, and the experiments that decide.
- [Agent contract](docs/agent-spec.md) — the short, example-led spec an agent follows, with every rule code it can hit.
- [An example bundle](examples/ledger/) — a small Python program and the `.sight/` that describes it.
- [Languages](docs/languages.md) — 15 languages, three layers, tiers.
- [Keymap](docs/keymap.md) — actions, contexts, presets, shortcuts.
- [Architecture](docs/architecture.md) — stack, modules, data flow, windows.
- [References](docs/references.md) — Zed, VS Code, CodeMirror, tree-sitter, LSP, Lattix, Sourcetrail, sigma.js.
- [Release](docs/release.md) — what a tag promises and the boxes still unticked.
- [Decisions](docs/decisions/) — the ADRs, including why there is no DSL and why the flow is a flowchart.

## The bet

Plain files beat a database, because a narrative you can review in a pull request is a narrative someone will keep true. A producer and a consumer beat an all-in-one editor, because the agent that saw the diff is the one that should write the story. And a protocol beats a private format, because the day a second editor can read `.sight/` is the day the format stops being ours.
