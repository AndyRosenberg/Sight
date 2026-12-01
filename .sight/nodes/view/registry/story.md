`resolveView` takes a subject and a view id, checks the registry, and returns the type descriptor or the default for the layer. A feature with no view file opens `flow`; a node opens `prose`. An unknown type is a warning, not a broken workspace.

The registry is the only place that knows which renderer to mount.
