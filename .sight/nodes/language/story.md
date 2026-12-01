The language domain answers three questions: what is this file, what is its shape, and what does the toolchain know about it?

The registry maps extensions and shebangs to a language and reports which capabilities are available. Highlighting runs in the webview with Lezer. Symbol extraction runs in Rust with tree-sitter, because anchors need a stable `path#kind:Symbol` across languages.

LSP is optional. When a server is installed and trusted, the domain bridges JSON-RPC and surfaces diagnostics and definitions; when it is absent, the editor still opens and highlights the file.
