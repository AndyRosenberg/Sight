The model is a tree of nodes with string ids, and a tree is the wrong shape to answer "what is at level two" ten thousand times a frame. The index keeps the same nodes as columns — kind, depth, parent, title, path — so a level is a slice of integers rather than a walk of a graph.

Nothing in the index is authored. It is built from the model on load and thrown away on the next load, which is why a bundle edited on disk never disagrees with what the app draws.
