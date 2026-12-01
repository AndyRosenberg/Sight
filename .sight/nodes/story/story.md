The story domain renders and edits the prose half of `.sight/`. It resolves `[[node.id]]` links to subjects, renders Markdown without trusting it, and opens a story in the same editor as code.

Editing a story is not a special mode: it is a buffer with a schema and a lint. The domain keeps the reading view and the editing view on the same file, so a change to a story is a normal save with a normal diff.
