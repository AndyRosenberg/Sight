A level is the coarsening, a slice is the cut, and the split is what makes the viewport cheap. The slice asks the level for its nodes and edges once, then answers every later question — which boxes are in view, which edges connect them — without touching the model again.

Putting the coarsening inside the slice would mean recomputing it per viewport. Putting the cut inside the level would mean a level that knows about screens.
