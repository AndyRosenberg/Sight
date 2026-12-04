# 0017. A story starts somewhere

Status: accepted

## The problem

The flow layout ranks nodes by the longest path into them, so column zero is where data enters and the last column is where it comes out. That answers "what happens next", and it answers it well, but it answers a question the reader has not asked yet. A reader who opens a system wants to know what *this* does, and the pipeline puts the thing they clicked somewhere in the middle of a machine with no beginning they care about.

Worse, a pipeline has one shape. Every reader of the same code sees the same picture, ranked from the same edge, even when two of them are asking opposite questions. One is following a click forwards to see what it sets off. The other is standing on the table everything is stored in, looking back to see what writes it. Both want the same nodes, and the pipeline serves neither, because the pipeline's zero is neither of their zeroes.

## The decision

A bundle may name a **walk**: a place to start reading. `[walk] entry` is the action a person takes — the click, the request, the keystroke — and `[walk] root` is the atomic thing everything else is made of, such as the table or the folder. A feature may name its own, and it wins over the workspace's, because a feature is a smaller story with a smaller start.

Asking for a walk changes one thing: **rank becomes hop distance from the origin, and the arrows stop deciding direction.** Everything the origin can reach in one step sits in the first row, everything two steps away in the second, and so on. Nodes the origin cannot reach keep their place in the picture but leave the walk: they sit one row past the end and the view dims them.

The arrows still carry their kinds, and they still point where they point. Only the ranking drops direction, because a click's consequences run both ways. The handler calls a service, and the service was called by the handler; a rank that followed arrows would put half of any story in a trailing column and call it unimportant.

## Why distance, and not something cleverer

Distance is the only measure that survives being wrong. PageRank, centrality, and "importance" all need a global view of the graph, which means the picture changes when an unrelated part of the repository changes, and a reader cannot tell why. Hops are local to the origin, cheap to compute, and explain themselves: a box is in row three because three arrows separate it from the thing you clicked.

It also has the property that matters for a map: the walk is stable under editing. Adding a node far from the origin does not move the origin's neighbours. A ranking that reshuffled every time an unrelated file changed would teach a reader to stop trusting the picture.

## The cost

Two readers looking at the same system now see two different pictures, and a screenshot no longer identifies a view. That is the price of the picture answering a question instead of describing a shape, and the address bar carries the difference: `?from=web.flow` is part of the subject, so a link still lands on exactly what the sender saw.

The walk also has to be declared. A bundle that names no walk draws the pipeline, so the feature is opt-in and a new bundle gets the old behaviour until an agent writes two ids. That is deliberate — the agent knows which of its nodes is the click and which is the table, and the app guessing would put the reader at a start nobody chose.

And a walk can be useless. In a small, densely connected system every node is three hops from every other, so every row fills and the picture reads as a blob. The ranking does not fail there; the system is simply that tightly coupled, and the walk says so honestly instead of inventing a hierarchy that the arrows do not support.
