# 0004 — Language scope and the three-layer language model

**Status:** accepted · 2026-11-29

## Context

A full editor needs highlighting, symbol navigation, and diagnostics for the languages developers actually use. Zed uses tree-sitter for syntax and LSP for intelligence. VS Code uses TextMate/Monarch for syntax and LSP for intelligence. We can follow the same split without building either editor.

## Decision

Support fifteen programming languages plus markup and config. Use three layers:

1. **Highlighting** — CodeMirror 6 Lezer grammars in the webview. Fast, no process.
2. **Symbols and anchors** — tree-sitter in Rust for `path#kind:Symbol` resolution and outline extraction. This is the layer Sight's narrative depends on.
3. **Intelligence** — optional LSP bridge in Rust. Detect installed servers; degrade gracefully when absent.

### Programming languages

Rust, TypeScript, JavaScript, Python, Go, C, C++, Java, C#, Ruby, PHP, Swift, Kotlin, Scala, SQL.

### Markup and config

HTML, CSS, JSON, YAML, TOML, Markdown, Shell, Dockerfile.

## Tiers

- **Tier 1 (v0):** Rust, TypeScript, JavaScript, Python, Ruby. Full loop: highlight, symbols, anchors, LSP.
- **Tier 2 (v1):** Go, C, C++, Java. Highlight, symbols, anchors; LSP where a server is detected.
- **Tier 3 (v1.x):** C#, PHP, Swift, Kotlin, Scala, SQL. Highlight and file-level anchors first; symbols as grammars land.

## Why

- Lezer grammars are small, fast, and already maintained for the editor we chose.
- Tree-sitter gives us language-agnostic symbol extraction, which is exactly what anchors need.
- LSP is optional infrastructure. Requiring a server to open a file would make the editor brittle.
- Tiering keeps the first vertical slice honest: five languages done well beats fifteen half-wired.

## Consequences

- We maintain a language registry with capability flags per language.
- Anchor resolution must have a file-level fallback when a grammar is missing.
- LSP process management is a real subsystem: spawn, initialize, shutdown, restart, and a per-workspace trust gate.
- Syntax highlighting and symbol extraction can disagree. The registry reports which layer is active so the UI can say "file-level anchor only".
