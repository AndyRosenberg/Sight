`workspace.folder` opens a directory and decides whether Sight is allowed to read it. It resolves the root, requires `.sight/workspace.toml`, loads ignore rules, and hands the index a stable path.

Opening a second folder replaces the workspace only after dirty buffers are resolved. The module does not walk the tree; it establishes the boundary the walker is allowed to cross.
