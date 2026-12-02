/**
 * Which grammar a path gets.
 *
 * The list follows `docs/languages.md`: the fifteen languages Sight
 * resolves anchors in, with the ones that ship a CodeMirror grammar first.
 * Everything else gets plain text, which is honest — a wrong grammar is
 * worse than no grammar, because it colours the code wrong and teaches the
 * reader to trust colour that means nothing.
 */

import type { Extension } from "@codemirror/state";
import { StreamLanguage } from "@codemirror/language";
import { rust } from "@codemirror/lang-rust";
import { javascript } from "@codemirror/lang-javascript";
import { python } from "@codemirror/lang-python";
import { cpp } from "@codemirror/lang-cpp";
import { java } from "@codemirror/lang-java";
import { json } from "@codemirror/lang-json";
import { ruby } from "@codemirror/legacy-modes/mode/ruby";
import { go } from "@codemirror/legacy-modes/mode/go";
import { shell } from "@codemirror/legacy-modes/mode/shell";
import { toml } from "@codemirror/legacy-modes/mode/toml";
import { yaml } from "@codemirror/legacy-modes/mode/yaml";

const BY_EXTENSION: Record<string, () => Extension> = {
  rs: () => rust(),
  ts: () => javascript({ typescript: true }),
  tsx: () => javascript({ typescript: true, jsx: true }),
  js: () => javascript(),
  jsx: () => javascript({ jsx: true }),
  mjs: () => javascript(),
  cjs: () => javascript(),
  py: () => python(),
  rb: () => StreamLanguage.define(ruby),
  c: () => cpp(),
  h: () => cpp(),
  cc: () => cpp(),
  cpp: () => cpp(),
  cxx: () => cpp(),
  hpp: () => cpp(),
  java: () => java(),
  go: () => StreamLanguage.define(go),
  json: () => json(),
  toml: () => StreamLanguage.define(toml),
  yml: () => StreamLanguage.define(yaml),
  yaml: () => StreamLanguage.define(yaml),
  sh: () => StreamLanguage.define(shell),
  bash: () => StreamLanguage.define(shell),
  zsh: () => StreamLanguage.define(shell),
};

/** Files whose name, not extension, says what they are. */
const BY_NAME: Record<string, () => Extension> = {
  Gemfile: () => StreamLanguage.define(ruby),
  Rakefile: () => StreamLanguage.define(ruby),
  "Cargo.toml": () => StreamLanguage.define(toml),
};

export function grammarFor(path: string): Extension {
  const name = path.split("/").pop() ?? path;
  if (BY_NAME[name]) return BY_NAME[name]();
  const ext = name.includes(".") ? name.split(".").pop()!.toLowerCase() : "";
  return BY_EXTENSION[ext]?.() ?? [];
}
