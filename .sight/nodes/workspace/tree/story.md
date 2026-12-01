`workspace.tree` is the model behind the file sidebar. It expands directories on demand, hides ignored paths, and overlays git status without re-walking the repository on every keystroke.

The tree never renders the filesystem directly. A directory can fail to read, a symlink can loop, and a repository can hold a hundred thousand files; the model has to survive all three and still answer "what is here?" in a frame.
