The graph knows nothing about SVG, and the canvas knows nothing about TOML. Between them the map domain turns an index into an argument: a graph is nodes and typed edges, a layout is where they sit, and the canvas is how they are drawn.

The graph knows nothing about SVG, and the canvas knows nothing about TOML. Feature maps and domain maps share the same model, which is why the change lens and the durable lens feel the same to use.

The canvas shows one map at a time, with focus and context, because the whole repository as a single graph is unreadable.
