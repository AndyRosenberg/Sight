/**
 * The editor theme: the paper the rest of the app is printed on.
 *
 * A code pane that arrives with its own colours is a window inside the
 * window. This maps CodeMirror's tokens onto the same ink, muted, accent
 * and line variables as everything else, so a file reads as part of the
 * page rather than as an embed.
 */

import { EditorView } from "@codemirror/view";
import { HighlightStyle, syntaxHighlighting } from "@codemirror/language";
import { tags as t } from "@lezer/highlight";

const ink = "var(--ink-soft)";
const muted = "var(--muted)";
const accent = "var(--accent)";

export const theme = EditorView.theme(
  {
    "&": {
      height: "100%",
      background: "var(--paper-raised)",
      color: ink,
      fontSize: "12.5px",
    },
    ".cm-scroller": {
      fontFamily: "var(--mono)",
      lineHeight: "1.55",
      overflow: "auto",
    },
    ".cm-content": { padding: "12px 0 40px", caretColor: accent },
    ".cm-gutters": {
      background: "var(--paper-raised)",
      border: "none",
      borderRight: "1px solid var(--line)",
      color: "color-mix(in srgb, var(--muted) 60%, transparent)",
      padding: "12px 0 40px",
    },
    ".cm-lineNumbers .cm-gutterElement": { padding: "0 8px 0 14px" },
    ".cm-activeLineGutter": { background: "transparent", color: accent },
    ".cm-activeLine": { background: "color-mix(in srgb, var(--accent-soft) 40%, transparent)" },
    "&.cm-focused": { outline: "none" },
    ".cm-selectionBackground, ::selection": {
      background: "color-mix(in srgb, var(--accent) 18%, transparent)",
    },
    "&.cm-focused .cm-selectionBackground": {
      background: "color-mix(in srgb, var(--accent) 22%, transparent)",
    },
    ".cm-cursor": { borderLeftColor: accent, borderLeftWidth: "2px" },
    ".cm-searchMatch": { background: "color-mix(in srgb, var(--accent) 20%, transparent)" },
    ".cm-anchorLine": { background: "var(--accent-soft)" },
  },
  { dark: false },
);

export const highlight = HighlightStyle.define([
  { tag: [t.keyword, t.moduleKeyword, t.controlKeyword], color: "#7a4a8c" },
  { tag: [t.string, t.special(t.string)], color: "#4a6b3a" },
  { tag: [t.comment, t.lineComment, t.blockComment], color: muted, fontStyle: "italic" },
  { tag: [t.number, t.bool, t.null], color: "#96602a" },
  { tag: [t.function(t.variableName), t.function(t.propertyName)], color: "#2f5f7a" },
  { tag: [t.typeName, t.className, t.namespace], color: "#7a4a2c" },
  { tag: [t.propertyName, t.attributeName], color: "#4a5a6b" },
  { tag: t.operator, color: muted },
  { tag: [t.tagName, t.angleBracket], color: "#7a4a8c" },
  { tag: t.invalid, color: "var(--danger)" },
]);

export const skin = [theme, syntaxHighlighting(highlight)];
