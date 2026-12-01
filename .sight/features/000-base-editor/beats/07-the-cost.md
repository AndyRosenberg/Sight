Every architectural choice here buys a loop and pays for it in supervision.

The Rust host means language servers and agents are child processes with lifecycles. A server can hang, crash, leak memory, or index a repository forever. The host needs timeouts, restart policy, cancellation, and a trust gate before it runs anything a workspace asks for. None of that is visible when it works, and all of it is visible when it does not.

Three language layers mean three sources of truth. Lezer may highlight a symbol that tree-sitter cannot resolve and an LSP server may disagree with both. The registry has to name the authority for each question, and the UI has to say when it is guessing.

Multi-window editing means the same buffer can be dirty in two places. The registry has to restore subjects after a crash without restoring stale text. A window whose node disappeared needs a tombstone, not a redirect.

The base editor is the smallest loop worth building, but it is not small. The next feature should earn its place by making that loop more useful, not by widening the surface.
