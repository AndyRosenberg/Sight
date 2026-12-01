There are two ways back and they are not the same. Up follows the hierarchy: a node id is a path, so the parent of `core.layout` is `core` and the trail can be computed from the id alone. Back follows the session, and no hierarchy can tell you where you were.

Because the URL is the subject, the second one is the browser's own history. `pushState` records a place, `replaceState` records a detail of the view, and `popstate` restores. There is no stack in this file, which is one fewer thing that can disagree with the address bar.

Obsidian needs a plugin for the first kind because a wiki link is a flat edge with no type. Here the id is already a path and every edge already has a kind, so both the trail and the neighbours are a projection of the model rather than an annotation of it.
