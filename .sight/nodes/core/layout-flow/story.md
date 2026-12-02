A grid of domains tells you the filing system. It does not tell you what happens when a request arrives, which is the first thing anyone opening a map of an unfamiliar system wants to know.

This ranks every box by the length of the longest path that reaches it. Data enters at rank zero, the first thing that consumes it sits one column right, and a node never sits left of anything it depends on. Four passes: break cycles by depth-first search and ignore the back edges for ranking only, because a cycle in a real dependency graph is a fact and hiding it would make the picture lie; rank by longest path so an edge never points backwards; order each column by the barycentre of its neighbours, four sweeps alternating direction; centre every column against the tallest.

Domains do not move anything. They survive as colour, because a reader still wants to know that these four boxes are the core and those three are the window, and colour carries that without deciding the order.

The cost is that a node with no edges has no rank. Putting all of them in column zero would read as "these happen first", so they go in a trailing column instead: present, not yet part of the pipeline. That column is where the map is honest about how much of the system is not connected to anything yet.
