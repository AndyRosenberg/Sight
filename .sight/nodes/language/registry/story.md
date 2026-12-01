`language.registry` maps a path to a language and a language to its capabilities. It answers three questions without guessing: can this file be highlighted, can its symbols be extracted, and is an LSP server available?

The registry is data, not behavior. Adding a language means adding a row and, when needed, a grammar and a server descriptor. The UI reads the capability flags to say `file-level anchor only` instead of pretending a feature works.
