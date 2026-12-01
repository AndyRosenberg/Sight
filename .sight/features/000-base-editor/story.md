## Before

The first plan treated Sight as a reader. You would open a map, read a story, and click through to source, then leave for an IDE to change anything. That split fails at the moment understanding turns into action. A reader who notices a wrong boundary has to find the file in another window, make the edit, and come back to a map that no longer matches.

## Pressure

The product only works if the map, the story, and the code are the same workspace. A developer should be able to fix a function while reading its node story, rewrite the story while looking at the diff, and hand the agent a selection without copying context into a chat box. That requires a real editor: buffers, save, conflict detection, syntax highlighting, symbol navigation, and language servers for the languages people actually use.

## Decision

Sight runs a Rust host with a webview UI. The host owns files, git, `.sight` parsing, language-server processes, agent processes, and the window registry. The webview owns CodeMirror, the visual layer, the narrative layer, and the palette. Views are projections: `flow` is the first visual view, `prose` the first narrative view, and `source` is the code view. Adding a view type is data, not a second model.

A buffer is the authority for text; a view is a pane showing it. The same buffer can appear twice, and an agent patch can be reviewed without owning a view.

Language support is three layers. Lezer highlights in the webview. Tree-sitter extracts symbols in Rust, because anchors need `path#kind:Symbol` to survive refactors. LSP is optional: a missing server leaves the editor useful, and a trusted server adds diagnostics and definitions. The registry reports which layers are active, so the UI never promises more than the file has.

The sight layer loads `.sight` once, validates it, and feeds the visual and narrative layers. The flow view shows the change lens; domain maps show the durable lens. The story is Markdown with validated `[[links]]`, editable in the same buffer as code.

The same index feeds live mode. While an agent writes code and `.sight` files, it pushes an event over a local socket and the visual layer updates. A blocking decision is a TOML file the agent opens and the human closes; the next turn carries the answer. The map is not a post-mortem.

The agent layer builds a bounded context packet from the subject, selection, and diff, sends it to a configured process, and turns the response into patches. The human approves hunks. The agent can write code and `.sight` files; it cannot silently rewrite the workspace.

## Cost

This architecture buys a real editing loop and pays for it in process management. Every language server is another lifecycle to supervise. Every agent is another trust boundary. Every buffer has to survive an external write, and every window has to survive a workspace reload.

The split between Lezer, tree-sitter, and LSP also means three sources of truth about a symbol. They will disagree. The registry has to say which one is authoritative for a given question, and the anchor layer has to fall back to the file when no grammar exists.

The base editor is not the whole product. It is the smallest loop that lets a developer read the shape, change the code, and tell the agent what they learned.
