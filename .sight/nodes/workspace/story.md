A workspace is a folder Sight has been trusted to read. The domain resolves the root, finds `.sight/`, applies ignore rules, and names the files the rest of the app depends on.

It does not own editors or tabs; it owns the ground they stand on. The file tree is a model, not a directory listing: it merges git status, ignore rules, and lazy expansion so a large repository does not become a large allocation.

A workspace is also where the event socket lives, under `.sight/run/`. One listener per workspace, keyed by a hash of the absolute path, so two windows cannot disagree about what exists.
