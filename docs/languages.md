# Language Support

Sight uses three layers. They fail independently, and the UI says which one is active.

| Layer | Runs in | Answers | Required |
|---|---|---|---|
| Highlighting | Webview (Lezer) | How does this look? | No |
| Symbols | Rust (tree-sitter) | Where is this definition? | No |
| Intelligence | Rust → LSP process | What does the toolchain know? | No |

Anchors always fall back to the file when a grammar or server is missing. A file never fails to open because a layer is absent.

## Scope

Fifteen programming languages plus markup and config.

| # | Language | Highlight | Symbols | LSP server | Formatter | Tier |
|---|---|---|---|---|---|---|
| 1 | Rust | `lang-rust` | tree-sitter-rust | rust-analyzer | rustfmt | 1 |
| 2 | TypeScript | `lang-javascript` | tree-sitter-typescript | typescript-language-server | prettier | 1 |
| 3 | JavaScript | `lang-javascript` | tree-sitter-javascript | typescript-language-server | prettier | 1 |
| 4 | Python | `lang-python` | tree-sitter-python | pyright / basedpyright | ruff | 1 |
| 5 | Go | `legacy-modes/go` | tree-sitter-go | gopls | gofmt | 2 |
| 6 | C | `lang-cpp` | tree-sitter-c | clangd | clang-format | 2 |
| 7 | C++ | `lang-cpp` | tree-sitter-cpp | clangd | clang-format | 2 |
| 8 | Java | `lang-java` | tree-sitter-java | jdtls | google-java-format | 2 |
| 9 | Ruby | `legacy-modes/ruby` | tree-sitter-ruby | ruby-lsp / solargraph | rubocop | 1 |
| 10 | C# | community | tree-sitter-c-sharp | OmniSharp / Roslyn | dotnet format | 3 |
| 11 | PHP | `legacy-modes/php` | tree-sitter-php | intelephense / phpactor | php-cs-fixer | 3 |
| 12 | Swift | community | tree-sitter-swift | sourcekit-lsp | swift-format | 3 |
| 13 | Kotlin | community | tree-sitter-kotlin | kotlin-language-server | ktfmt | 3 |
| 14 | Scala | community | tree-sitter-scala | metals | scalafmt | 3 |
| 15 | SQL | `legacy-modes/sql` | tree-sitter-sql | sqls | sqlfluff | 3 |

Markup and config: HTML, CSS, JSON, YAML, TOML, Markdown, Shell, Dockerfile. Highlighting is expected; symbols are file-level unless a grammar is trivial.

## What 0.1 ships

Highlighting is real for Rust, TypeScript, JavaScript, Python, C, C++, Java, Go, Ruby, JSON, TOML, YAML and Shell. Anything else opens as plain text, which is honest: a wrong grammar colours the code wrong and teaches the reader to trust colour that means nothing.

Symbols are still a substring search for a declaration keyword followed by the name. That is the next layer to replace, and `docs/release.md` carries it as a 0.3 item rather than a 0.1 one, because a substring that misses a symbol shows the file instead of failing — which is the fallback the format already promises.

## Tiers

- **Tier 1 (v0):** Rust, TypeScript, JavaScript, Python, Ruby. The full loop: highlight, symbols, anchors, LSP, format. "v0" means the first release, not the Phase 2 slice; Ruby must pass the full loop before v0 ships.
- **Tier 2 (v1):** Go, C, C++, Java. Highlight and symbols mandatory; LSP when the server is installed.
- **Tier 3 (v1.x):** C#, PHP, Swift, Kotlin, Scala, SQL. Highlight and file-level anchors first; symbols as grammars land.

Tier 3 is not a promise that every language gets the full loop on day one. It is the order in which the registry grows.

## The registry

Each language is a row with capability flags:

```ts
type Language = {
  id: string;
  extensions: string[];
  filenames?: string[];
  shebangs?: string[];
  highlight: boolean;
  symbols: boolean;
  lsp?: { command: string; args: string[]; rootMarkers: string[] };
  format?: { command: string; args: string[] };
};
```

The registry is data. Adding a language means adding a row and, when needed, a grammar and a server descriptor. The UI reads the flags and labels a file `file-level anchor only` when symbols are unavailable.

## LSP lifecycle

1. Detect the server binary on `PATH` or in the workspace toolchain.
2. Require workspace trust before spawning.
3. Spawn with stdio, initialize with the workspace root, and store capabilities.
4. Route requests with a timeout and a cancellation token.
5. Restart on crash with a backoff; give up after three failures.
6. Shut down on workspace close and app exit.

A missing server is not an error. A server that hangs is killed, not awaited forever.

## Why Lezer and tree-sitter

Lezer is the editor's native grammar system. It gives incremental highlighting with no process and no IPC.

Tree-sitter gives a uniform symbol model across languages, which is what anchors need. It is also what Zed uses for structural selection and syntax. We use it only for symbols and ranges in v0; structural editing can come later.

The two can disagree. The registry names the authority for each question: highlighting from Lezer, definition ranges from LSP when available, symbol ranges from tree-sitter otherwise, file-level as the final fallback.
