`shell.windows` maps a subject to a window. Subjects are strings: `workspace`, `feature:<id>`, `node:<id>`, `code:<path>#<symbol>`, `agent:<id>`. Opening a subject that already has a window focuses it instead of creating a duplicate.

The registry persists labels, subjects, and geometry, then rebuilds them on launch. A window whose subject disappeared shows a tombstone with a close action; it never silently navigates somewhere else.
