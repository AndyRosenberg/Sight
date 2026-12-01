`editor.view` owns a CodeMirror instance and the state that belongs to a pane: selections, scroll, decorations, folds, and undo history. The same buffer can be shown in two views, so view state never lives on the buffer.

The view asks the language domain for highlighting and symbols, and the editor domain for the buffer. It does not save, open, or validate anything. It renders and reports intent.
