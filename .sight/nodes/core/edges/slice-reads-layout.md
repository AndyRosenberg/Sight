The slice asks the layout where each box goes before it answers, because a slice without coordinates is a list of names and every view would have to place them again. The read happens once per request and the request throws the answer away, so two
windows looking at the same level cannot disagree about where a box sits.

The direction matters. Layout never asks the slice what to place: it receives nodes and edges and returns positions, which is why the flow layout and the tree layout can differ without either knowing what a view is.
