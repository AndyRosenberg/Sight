`story.render` turns a story file into a readable page. It renders Markdown with a restricted renderer, resolves `[[id]]` links to subjects, and decorates anchors with a hover preview.

It never executes HTML from a story and never fetches a link at render time. The reading view is the default; editing is one keystroke away. The module's job is to make the prose feel like part of the editor, not a separate documentation site.
