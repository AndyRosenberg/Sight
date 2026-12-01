The sight layer is the reason the editor exists, and it is deliberately the least magical part of the app.

The loader walks `.sight/` once, parses TOML, and builds an index. It does not watch, write, or render. The validator checks the index against the contract: ids match paths, anchors exist, maps reference real nodes, links resolve, stories fit their budgets, and banned phrases are absent. The same answer powers the CLI, the app, and the agent brief, so there is no second opinion to argue with.

The visual layer reads the index through one graph model. A feature map is the change lens: added, changed, and removed nodes. A domain map is the durable lens: the modules that make up a domain. The canvas draws one view at a time with focus and context, because the whole repository as a single graph is unreadable.

The flowchart is one view type, not the model. A timeline, a matrix, or a diff can read the same graph later. The files do not change when the view does.

The story pane renders Markdown with validated `[[links]]` and opens the same file in the editor when you want to change it. Clicking an anchor asks the language layer for the symbol range and opens the source at that range. The narrative and the code are two views of the same workspace, not two applications.
