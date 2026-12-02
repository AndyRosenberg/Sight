Two views of one buffer is the case that decides the design: view state never lives on the buffer. `editor.view` owns a CodeMirror instance and the state that belongs to a pane — selections, scroll, decorations, folds, and undo history.

The view asks the language domain for highlighting and symbols, and the editor domain for the buffer. It does not save, open, or validate anything. It renders and reports intent.
