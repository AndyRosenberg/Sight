`shell.app` is the Tauri builder and the state it manages. It creates the first window, loads settings, restores the last workspace, and binds the event socket. It owns shutdown order: stop the agent, stop language servers, flush dirty buffers, then exit.

The module is intentionally boring. If startup logic starts making product decisions, it belongs to the domain that owns the decision.
