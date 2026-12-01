import MarkdownIt from "markdown-it";

/**
 * Narrative is markdown with one addition: `[[node-id]]` links a story to
 * the map. The link is rewritten into ordinary markdown before parsing, so
 * the renderer stays a renderer and the HTML stays escaped. No sanitizer is
 * needed because no raw HTML is ever accepted — a story is prose, and prose
 * that needs a `<div>` is a story that should have been a view.
 */
const md = new MarkdownIt({ html: false, linkify: false, breaks: false });

export interface LinkTarget {
  /** Node id or feature id. */
  id: string;
  /** What the link should read as. Falls back to the id. */
  title?: string;
}

export function render(text: string, resolve: (id: string) => string | undefined): string {
  const withLinks = text.replace(/\[\[([^\]]+)\]\]/g, (_match, id: string) => {
    const title = resolve(id.trim()) ?? id.trim();
    return `[${title}](#node:${id.trim()})`;
  });
  return md.render(withLinks);
}

/** Pull `#node:<id>` out of a click, so panes can navigate without routing. */
export function linkTarget(event: MouseEvent): string | null {
  const anchor = (event.target as HTMLElement | null)?.closest?.("a");
  if (!anchor) return null;
  const href = anchor.getAttribute("href") ?? "";
  return href.startsWith("#node:") ? href.slice(6) : null;
}
