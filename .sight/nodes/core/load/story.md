The loader walks the folder, parses every TOML it finds, and returns either a model or a list of complaints. It never returns a half model with a hole in it, and it never panics on a file a human typed.

A parse failure becomes a diagnostic with the file and the position, and the rest of the bundle still loads. This matters more than it sounds: a broken bundle must still draw, because the person who broke it is usually the person looking at the screen. Refusing to open would mean the error and the evidence for it are in different windows.

Parents are not stored. `nodes/core/index/` implies that `core.index` has parent `core`, and the loader derives that from the path so a bundle cannot claim a tree it does not have on disk. Domain maps and layouts attach to their nodes on the way out, which keeps a node's story and its edges in one place in the model even though they live in three files.

The loader is forgiving about shape and strict about identity. A node without a title is a bug worth reporting. A node whose folder name disagrees with its id is a bug worth refusing.
