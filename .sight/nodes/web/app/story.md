The window is three strips. A header with the level pills, the breadcrumb, and the feature badge. A view on the left. A pane on the right that holds either a story or the code it points at.

Level pills show node counts, so the reader can see what a click costs before making it. Breadcrumbs come from the id, not from a navigation history, so a deep link and a long walk produce the same header.

The URL is the subject. `?level=2&node=editor.buffer&pane=code` opens exactly that, which is how a second window is opened and how a screenshot asks for the same thing a click would. There is no separate state store to keep in sync, because the address bar is the store and it is already shareable.

Planned anchors do not error. A node whose code nobody has written yet shows a story and a note, because a map that refuses to describe what nobody has built yet can only ever describe the past.
