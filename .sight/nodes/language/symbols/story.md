`language.symbols` extracts definitions from source with tree-sitter and resolves a `path#kind:Symbol` anchor to a line range. It is the layer that lets a story point at `Workspace::load` instead of a line number that will drift.

When a grammar is missing, the anchor falls back to the file. When a symbol disappears, the anchor is reported as broken rather than silently retargeted. The index is rebuilt for the files that changed, not the whole repository.
