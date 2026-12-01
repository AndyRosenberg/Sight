Language support is three answers to three different questions, and they do not come from the same place.

The registry answers "what is this file?" It maps extensions and shebangs to a language and reports which capabilities exist. A `.svelte` file and a `.ts` file may share a TypeScript grammar but not a language server.

Lezer answers "how should this look?" It runs in the webview and turns text into highlighted tokens without a process. It is fast enough to run on every keystroke.

Tree-sitter answers "where is this symbol?" It runs in Rust, extracts definitions, and resolves `path#kind:Symbol` to a range. This is the layer the narrative depends on, because a story that points at a line number rots on the next commit.

LSP answers "what does the toolchain know?" It is optional. When `rust-analyzer` or `typescript-language-server` is installed and trusted, the host bridges JSON-RPC and the editor gets diagnostics, definitions, and references. When no server exists, the file still opens, still highlights, and still has file-level anchors. The UI says which layer is active instead of pretending all three are always there.
