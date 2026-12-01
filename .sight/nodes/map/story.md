The map domain turns an index into an argument. A graph is a set of nodes and typed edges; a layout is where they sit; the canvas is how they are drawn.

The graph knows nothing about SVG, and the canvas knows nothing about TOML. Feature maps and domain maps share the same model, which is why the change lens and the durable lens feel the same to use.

The canvas shows one map at a time, with focus and context, because the whole repository as a single graph is unreadable.
