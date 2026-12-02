A view reads a buffer and owns nothing it can lose. Selections, scroll, and undo history belong to the view; the text and its fingerprint belong to the buffer. That split is what lets the same file be open in two panes with two cursors, and what lets an agent's patch land in a buffer a human is looking at.

The read goes one way. A buffer never asks a view whether its text is current, because a buffer with two views has no answer.
