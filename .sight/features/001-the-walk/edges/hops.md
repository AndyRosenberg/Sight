The layout takes an origin and returns two things: the order of the rows, and
the distance of every box. Rank by distance replaces rank by longest path, and
nothing else about the placement changes, which is why a walk and a pipeline
draw the same boxes in the same kind of order.
