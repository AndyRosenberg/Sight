`language.lsp` starts language servers, speaks JSON-RPC over stdio, and translates the results the editor needs: diagnostics, definition, references, hover, rename.

Servers are external processes with their own lifecycle; the module owns spawn, initialize, shutdown, restart, and crash isolation. A missing server is not an error. A server that hangs must not hang the editor, so every request has a timeout and a cancellation path. The module never runs a server in a workspace the user has not trusted.
