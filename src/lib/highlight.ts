/**
 * A small highlighter, not a parser.
 *
 * It knows comments, strings, numbers, and a word list that covers the
 * languages Sight ships with. It does not know scope, generics, or macros,
 * and it does not pretend to: when a real editor lands here (CodeMirror
 * with a tree-sitter grammar), this file is deleted, not extended.
 *
 * Escaping happens per token rather than up front, because escaping first
 * would turn every quote into `&quot;` and there would be no strings left
 * to find.
 */

const KEYWORDS = new Set(
  `fn let mut pub impl struct enum trait use mod return if else match for while loop const static async await move ref self Self super crate where type dyn
   class function export import from new this typeof instanceof extends constructor interface implements readonly public private protected
   def end do nil elsif unless begin rescue require module attr_reader
   int char void float double long short unsigned signed bool true false NULL nullptr
   package func var go defer chan select range map
   and or not in is as with try except finally raise pass lambda yield global nonlocal
   true false null undefined None True False
   if else for while switch case default break continue throw`
    .split(/\s+/)
    .filter(Boolean),
);

const RE = new RegExp(
  [
    "(\\/\\/[^\\n]*|#[^\\n]*|\\/\\*[\\s\\S]*?\\*\\/)", // comment
    "(\"(?:[^\"\\\\\\n]|\\\\.)*\"|'(?:[^'\\\\\\n]|\\\\.)*'|`(?:[^`\\\\]|\\\\.)*`)", // string
    "(\\b\\d+(?:\\.\\d+)?\\b)", // number
    "([A-Za-z_][A-Za-z0-9_]*)", // word
  ].join("|"),
  "g",
);

function escape(text: string): string {
  return text
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;");
}

export interface Line {
  number: number;
  html: string;
  /** The raw text, kept so anchor matching reads code and not markup. */
  text: string;
}

export function highlight(source: string): Line[] {
  return source.split("\n").map((line, index) => {
    let out = "";
    let last = 0;
    RE.lastIndex = 0;
    let match: RegExpExecArray | null;
    while ((match = RE.exec(line))) {
      out += escape(line.slice(last, match.index));
      const [text, comment, string, number, word] = match;
      if (comment) out += `<i class="c">${escape(text)}</i>`;
      else if (string) out += `<i class="s">${escape(text)}</i>`;
      else if (number) out += `<i class="n">${escape(text)}</i>`;
      else if (word && KEYWORDS.has(word)) out += `<i class="k">${escape(text)}</i>`;
      else out += escape(text);
      last = match.index + text.length;
    }
    out += escape(line.slice(last));
    return { number: index + 1, html: out || "&nbsp;", text: line };
  });
}

/** Best-effort line for an anchor, so the pane can open where the node is. */
/**
 * Words that introduce a declaration of each anchor kind, in the languages
 * Sight supports. The anchor already says what it points at; these only
 * help pick the right line when the name appears more than once.
 */
const DECLARES: Record<string, string[]> = {
  function: ["fn", "function", "def", "func", "fun", "sub", "void", "int", "static", "public", "private"],
  method: ["fn", "function", "def", "func", "fun", "sub"],
  class: ["class", "struct", "interface", "object", "enum", "trait", "record"],
  type: ["class", "struct", "interface", "enum", "trait", "type", "typedef", "record", "union"],
  constant: ["const", "constexpr", "static", "final", "let"],
  variable: ["let", "var", "const", "static", "final"],
  field: ["let", "var", "const", "static", "final"],
  module: ["mod", "module", "namespace", "package"],
  decl: [],
};

/**
 * The line where a symbol is declared. Best effort by design: an anchor is
 * a path plus a name, and no two languages agree on how to spell the rest,
 * so this looks for the name as a whole word and prefers a line that also
 * carries a declaration keyword. A wrong guess scrolls to the right file,
 * which is most of the value.
 */
export function findAnchor(lines: Line[], symbol: string | null): number | null {
  if (!symbol) return null;
  const [kind, ...rest] = symbol.includes(":") ? symbol.split(":") : ["decl", symbol];
  const name = rest.join(":") || symbol;
  const leaf = name.split(".").pop() ?? name;
  if (!leaf) return null;

  const escaped = leaf.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  const word = new RegExp(`(^|[^A-Za-z0-9_])${escaped}([^A-Za-z0-9_]|$)`);
  const keywords = DECLARES[kind] ?? [];

  let loose: number | null = null;
  for (const line of lines) {
    const text = line.text;
    if (!word.test(text)) continue;
    if (keywords.some((k) => new RegExp(`(^|[^A-Za-z0-9_])${k}\\s`).test(text))) return line.number;
    if (loose === null) loose = line.number;
  }
  return loose;
}
