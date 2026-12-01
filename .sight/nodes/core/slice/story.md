A slice is the answer to one question: which nodes and edges are visible at this level, inside this viewport, and where does each box go. It is the only thing that crosses to the client, and it is deliberately smaller than the model — a view that has the whole system cannot accidentally render all of it.

The request carries a level, an optional scope, an optional viewport, a limit, and an optional feature. Truncation is always reported with the true total, so a client can say "showing 300 of 4,812" instead of quietly lying. The order is deterministic: state, then id. Two identical requests produce identical bytes, which is what makes screenshots and diffs usable as tests.

Placement happens here rather than in the browser. Layout is a property of the level, the level is a property of the bundle, and both are things the client should not have to know about. The cost of drawing five thousand boxes is a separate problem with a separate answer.
