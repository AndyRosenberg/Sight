Everything a bundle can say, said once, in types. `Node` is the atom: an id, a kind, a title, a summary, a band, a state, and a list of anchors. `Anchor` is the one bridge to code, and it carries three things that must never be inferred — a path, a selector inside that path, and whether the code has been written yet.

The model is deliberately smaller than the format. The format may grow a key that the model ignores for a version; the model may not hold a shape the format cannot express. When those two drift, the loader is what breaks, and it breaks loudly.

`Band` splits code from runtime from document, because a node that points at a file and a node that points at a running process are not the same kind of claim even when they share a box on screen. `State` is the difference between what we said and what we built, and it is computed rather than authored — the author cannot declare a node implemented.
