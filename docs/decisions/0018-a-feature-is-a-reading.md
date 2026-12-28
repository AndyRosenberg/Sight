# 0018. A feature is a reading, not a filter

Status: accepted

## The problem

A bundle can hold several features, and the app showed exactly one of them. It
was always the first folder in `features/`, its map supplied the states, its
layout supplied the positions, and its title sat in the header as a chip nobody
could press. A repository with four features was a repository where three of
them could not be seen.

The obvious repair is a filter: pick a feature, hide the nodes it does not
name. That answer is wrong here for the same reason it is wrong everywhere else
in Sight. A reader who sees nine boxes where the system has twenty learns that
the system is nine boxes. The next question is "where did the rest go", and the
answer is a menu, which is a place a reader should never have to look to
understand a picture.

## The decision

**A feature is a reading of the same code.** Picking one changes three things
and removes nothing.

The map lights the parts the story is about and draws the rest at a lower
weight. "About" includes containment: at level one a feature that names
`api.flows` lights the `api` domain, because a domain that holds a character is
part of the cast. The frame fits the story rather than the whole drawing, so
the reader lands on what they chose, and a pan still finds the rest.

The reading pane opens the feature's declared walkthrough when one exists;
otherwise it says the feature's own prose: Before, Pressure, Decision, Cost,
then the beats in order, then the cast. Clicking a part of the cast is how a
reader gets from the story to the code it is about. See [0021](0021-a-walkthrough-is-a-view.md).

The address bar records the reading. `?feature=001-let-them-in` is part of the
subject, so flipping is a navigation: back returns to the reading you left, and
a link lands on the story the sender was in.

With no `feature`, the map is the whole system, every box lit, no change marked.
A bundle no longer opens on whichever feature happens to sort first. A change
only exists relative to a story, so nothing claims to be added or removed until
a reader picks one.

## Why not the first feature by default

Opening on the first feature is a guess, and it is a guess that costs the
reader information: the four domains that story does not touch arrive dimmed,
which reads as "not part of anything" rather than "not part of this". A
repository's front door should show the repository. The stories are one click
away and they announce themselves.

## The cost

Two weights of pale now mean two different things. A box is pale because it is
off the walk, or because it belongs to another story, and when both are on the
legend has to say both in one sentence. That sentence is longer than a legend
should be, and it is the honest version of a picture that is doing two jobs at
once.

The lens also depends on the feature map being a good cast list. A feature that
names three nodes out of sixty will dim most of the screen and look broken,
which is a true statement about the feature and not about the app. An agent
writing a feature has to name the parts its story is actually made of; the map
is no longer decoration.

## Revisit when

A bundle grows features that overlap so heavily that flipping between them
barely moves the picture. At that point the reading is not the feature, it is
the pair — and the app would need to say which two, which is a different
address bar and a different decision.
