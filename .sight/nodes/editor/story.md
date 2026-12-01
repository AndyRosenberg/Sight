The editor domain turns a file into a buffer and a buffer into a view. The buffer is the authority for text, version, dirty state, and save. CodeMirror holds the view state: selections, decorations, scroll, and undo history.

Keeping those separate matters because a file can be open in two panes, and because the agent can propose a patch without owning a view. The editor never reads the disk directly; it asks the workspace. It never decides what a symbol means; it asks the language domain.
