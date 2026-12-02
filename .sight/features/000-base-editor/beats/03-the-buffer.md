A buffer is not a view. The buffer owns the text, the version, the dirty flag, and the content hash. A view owns the selection, the scroll position, the folds, and the undo history for one pane. The same buffer can be open in two panes, and an agent can propose a patch against it without owning either pane.

That separation is what makes save safe. Before writing, the buffer checks the hash it last saw against the hash on disk. If they differ, the save becomes a conflict: the human sees both versions and chooses. A silent overwrite is never acceptable when a language server, a formatter, or an agent may have touched the file.

The agent path uses the same rule. A patch carries the hash the agent built it against. If the file moved, the patch is rejected or shown as a conflict. The buffer does not care who wrote the bytes. It only cares whether the bytes it is about to replace are the bytes it read.
