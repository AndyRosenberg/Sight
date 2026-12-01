`map.graph` turns a `map.toml` into nodes and edges the canvas can draw. It validates references against the index, attaches diff state from the feature, and keeps edge direction and kind intact.

The model is deliberately small. It has no layout, no colors, and no DOM. Those belong to the layout engine and the canvas, which can change without touching the meaning of the map.
