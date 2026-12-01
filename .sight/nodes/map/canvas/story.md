`map.canvas` draws one graph in SVG. It receives positioned nodes and edges, renders kind, title, state, and focus, and turns pointer input into intents: select, drill in, open in window, pin.

Pan and zoom are local view state; they never mutate the graph. The canvas shows focus and context rather than the whole graph, because a map that needs a minimap to be read has already failed.
