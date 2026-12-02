# 0015. Conditions live on edges

Status: accepted

## The problem

The first version of the format let an edge say two things: `from`, `to`, `kind`, and a `label`. Everything else about the connection had to go into the label, and a label is a caption: eighty characters, no structure, nothing the app can filter on.

The obvious fix was a new node kind. `condition` would be a box on the map between the two things it separates, with a `when` fact on it. It draws well in a diagram of a decision, and it is wrong here, because a condition has no independent identity. Nothing else in the bundle points at it. It has no story of its own, no anchor, no state. It exists only as the reason an arrow is drawn, and a box that only exists to decorate an arrow is a box the reader has to decode.

The density budget made the argument concrete. A twenty-node map with nine conditional edges becomes twenty-nine boxes, and the reader's eye now has to travel through nine nodes that are not places, to reach the places.

## The decision

An edge carries three optional facts, and there is no node kind for a condition:

```toml
[[edges]]
from = "api.flows"
to = "notify.mail"
kind = "emits"
label = "the mail about a flow"
when = "When the transaction committed"
cardinality = "many"
optional = true
```

`when` is the condition. `cardinality` is `one` or `many` for the target side. `optional` says the arrow may be absent, and it requires `cardinality`, because "maybe one" and "maybe many" are different claims and a bare boolean cannot say which.

`when` is a sentence a person would say, opening with `When`, `If`, `Unless`, `Once`, or `While`, and it names something. The checker enforces this (`edge.when_voice`), not the documentation, because the failure mode is a fragment that reads fine in isolation: "the team matches" is grammatical, and it matches what?

A merged edge — several arrows collapsed into one line between two hulls — carries none of these. There is no honest way to say which of nine conditions survived the collapse, so the merged edge says nothing and the reader drills in to see them.

## The cost

An edge is now a small object rather than a tuple, and every surface that reads an edge has to carry three more optional fields. The slice API grew, the layout merge had to decide what to drop, and the frontend edge type grew with it.

The rule that a merged edge drops its attributes is a real loss: a reader at level one sees a count and no conditions at all. The alternative was picking a representative condition and quietly lying about the other eight, and a map that lies once is a map nobody checks.
