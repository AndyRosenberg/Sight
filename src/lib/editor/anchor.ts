/**
 * Where an anchor lands.
 *
 * The anchor already says what it points at; these words only help pick the
 * right line when the name appears more than once. It is a guess, and it
 * says so: a wrong guess scrolls to the right file, which is most of the
 * value, and the reader can see it is the wrong line.
 */
/** Words that introduce a declaration of each anchor kind. */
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
export function findAnchor(text: string, symbol: string | null): number | null {
  const lines = text.split("\n");
  if (!symbol) return null;
  const [kind, ...rest] = symbol.includes(":") ? symbol.split(":") : ["decl", symbol];
  const name = rest.join(":") || symbol;
  const leaf = name.split(".").pop() ?? name;
  if (!leaf) return null;

  const escaped = leaf.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  const word = new RegExp(`(^|[^A-Za-z0-9_])${escaped}([^A-Za-z0-9_]|$)`);
  const keywords = DECLARES[kind] ?? [];

  let loose: number | null = null;
  for (let i = 0; i < lines.length; i += 1) {
    const line = lines[i];
    if (!word.test(line)) continue;
    if (keywords.some((k) => new RegExp(`(^|[^A-Za-z0-9_])${k}\\s`).test(line))) return i + 1;
    if (loose === null) loose = i + 1;
  }
  return loose;
}
