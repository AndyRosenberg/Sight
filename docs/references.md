# References

We copy behavior and conventions, not code. These are the sources worth reading before building the editor layer.

## Zed

Zed is the closest model for a fast native editor with tree-sitter syntax and an action-based keymap.

- Editor core: `crates/editor` — buffer/view split, selections, multi-cursor, decorations.
- UI framework: `crates/gpui` — retained-mode GPU UI. We use the webview instead, but the event and focus model is instructive.
- Language layer: `crates/language` — tree-sitter, syntax maps, injections, language servers.
- Project layer: `crates/project` — worktree, buffers, diagnostics, LSP coordination.
- Keymaps: `assets/keymaps/default-macos.json` — actions, contexts, chords, presets.
- Docs: <https://zed.dev/docs/key-bindings> and <https://zed.dev/docs/languages>.

The useful lesson is the split: tree-sitter for structure, LSP for intelligence, actions for input.

## VS Code

VS Code is the compatibility baseline most developers already know.

- Text model: `src/vs/editor/common/model/textModel.ts` — pieces, markers, undo, versioning.
- View: `src/vs/editor/browser/view` — view lines, decorations, viewport.
- Keybindings: `src/vs/platform/keybinding` — when-clauses, precedence, chords.
- Language features: `src/vs/editor/common/languages` — provider interfaces for definition, references, diagnostics.
- Workbench: `src/vs/workbench` — editors, groups, tabs, layout.

The useful lesson is the provider interface: the editor asks for a definition; it does not know which language server answers.

## CodeMirror 6

- System guide: <https://codemirror.net/docs/guide/>
- Language packages: <https://github.com/codemirror/language-data>
- Lezer: <https://lezer.codemirror.net/>

CodeMirror is the editor core. We add a command layer, a buffer authority, and a save protocol above it.

## Tree-sitter

- Docs: <https://tree-sitter.github.io/tree-sitter/>
- Grammars: <https://github.com/tree-sitter>
- Rust bindings: <https://docs.rs/tree-sitter>

Used for symbol extraction and `path#kind:Symbol` anchors, not for highlighting.

## LSP

- Specification: <https://microsoft.github.io/language-server-protocol/>
- Servers: rust-analyzer, typescript-language-server, pyright, gopls, clangd, jdtls, ruby-lsp.

The bridge is optional. A missing server degrades the editor; it does not break it.

## Prior art for the protocol

- Mermaid: a diagram DSL. Useful as a comparison, not a model. <https://mermaid.js.org/>
- Structurizr / C4: architecture as a model with multiple views. The closest precedent for "one model, many views." <https://structurizr.com/>
- Language Server Protocol: a protocol that editors implement independently. The model for a resolver contract. <https://microsoft.github.io/language-server-protocol/>
- Debug Adapter Protocol: another proof that a small protocol can outlive one editor.

## Prior art for scale

Five sources shaped [0011](decisions/0011-viewport-cost.md), and each one answers a different stage of the pipeline.

- **Lattix, hierarchical DSM.** "Lattix leverages the power of hierarchical Dependency Structure Matrix (DSM) to enable visualizations of large complex systems which would otherwise be impossible with box-and-arrow style diagrams." The clearest statement that the arrow diagram is one projection and the one that fails first. <https://docs.lattix.com/lattix/modelingComplexSystems/ModelingComplexSystems.html>
- **Sourcetrail.** A code graph in SQLite, queried on demand rather than loaded. The precedent for an index that is a file. <https://deepwiki.com/CoatiSoftware/Sourcetrail/2.2-storage-and-indexing-architecture>
- **rust-analyzer, durable incrementality.** Salsa's query graph with early cutoff: a change re-runs dependents and stops where a result is unchanged. <https://rust-analyzer.github.io/blog/2023/07/24/durable-incrementality.html>
- **Sigma.js rendering.** Tens of thousands of nodes: every node is an SDF quad, labels come from a glyph atlas, picking reads an id-colour framebuffer, attributes live in data textures. No node is a DOM element. <https://www.sigmajs.org/concepts/rendering/>
- **Mermaid's limit, and why.** `maxTextSize` defaults to 50,000 characters and `maxEdges` to 500, which limits the diagram source, not the diagram — so a large graph fails to render rather than rendering badly. The cause is layout on the single-threaded DOM, superlinear in nodes; a native heuristic on the same input is reported at 14 ms against ~4,000 ms. <https://www.websequencediagrams.com/blog/how-to-fix-maximum-text-size-diagram-exceeded-in-mermaidjs>

For contrast, code forges truncate and say so: GitHub's tree API returns `truncated: true` above roughly 100,000 entries and caps a single directory at 3,000. Reporting truncation is the honest half of that pattern; refusing to draw is the half worth discarding.
