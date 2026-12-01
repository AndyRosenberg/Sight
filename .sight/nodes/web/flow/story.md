Boxes, hulls, and edges on an SVG canvas. A hull is a group; a box is a leaf; a box with a chevron is a door. Clicking a door goes in a level, clicking anything else reads it, so the same gesture means "go deeper" only where deeper exists.

Selection dims everything outside the neighbourhood instead of removing it. The point of a map is the whole shape, and a filter that hides the rest trades one kind of confusion for another. The dimmed nodes are still there to be found.

Zoom is cursor-anchored and the initial fit is capped, because a twelve-node diagram scaled to fill a large window is a poster, not a diagram. Edges are drawn as curves between box edges, and an edge that collapsed into a single hull becomes a count on that hull rather than a line that leaves and returns to the same box.
