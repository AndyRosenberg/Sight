The buffer is the authority for a file's text. It holds the path, the text it last read or wrote, and the fingerprint that text came from. The view — selections, scroll, undo history — belongs to CodeMirror, and CodeMirror throws it away whenever the file changes.

Saving hands the host the fingerprint it read, and the host compares it against the file before writing. A mismatch is a refusal, not an overwrite: an agent editing the same file while you read it is the normal case here, so the buffer never assumes it is the only writer. That assumption is what makes an agent's edits safe to review rather than something you discover by losing your own.

A planned anchor points at a file nobody has written yet, so the buffer opens with a placeholder and refuses to save. The pane still shows where the code is going to live, which is more useful than an empty pane and an error.
