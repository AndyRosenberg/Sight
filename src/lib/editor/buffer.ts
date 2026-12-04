/**
 * A file's text, and the fingerprint it was read at.
 *
 * The buffer is the authority for text, version, dirty state and save. The
 * view — CodeMirror's selections, decorations, scroll and undo history — is
 * somebody else's problem, which is what lets the same file be open in two
 * panes and lets an agent propose a change without owning a view.
 *
 * The buffer never assumes it is the only writer. Before it writes it hands
 * the host the fingerprint it read, and the host refuses the write if the
 * file on disk no longer matches. That refusal is not an error to swallow:
 * it is the whole reason two writers can share a folder.
 */

import * as api from "../bridge";

export class Buffer {
  readonly path: string;
  readonly symbol: string | null;
  /** Where the anchor lands, as the checker resolved it. Null when the
   *  anchor names nothing or the file is planned. */
  readonly line: number | null;
  /** The fingerprint this text came from. Empty when the file is planned. */
  sha: string;
  /** The text as last read or written: what `revert` goes back to. */
  baseline: string;

  constructor(
    path: string,
    symbol: string | null,
    text: string,
    sha: string,
    line: number | null = null,
  ) {
    this.path = path;
    this.symbol = symbol;
    this.line = line;
    this.baseline = text;
    this.sha = sha;
  }

  /**
   * Read a file. A planned anchor points at a file nobody has written yet,
   * and saying so in the buffer is more useful than an error toast: the
   * pane still shows where the code is going to live.
   */
  static async open(
    path: string,
    symbol: string | null,
    line: number | null = null,
  ): Promise<Buffer> {
    try {
      const file = await api.source(path);
      return new Buffer(path, symbol, file.text, file.sha, line);
    } catch {
      return new Buffer(
        path,
        symbol,
        `// ${path}\n//\n// Not written yet. This anchor is planned.\n`,
        "",
      );
    }
  }

  /** True when nothing has been read, so there is nothing worth saving. */
  get planned(): boolean {
    return this.sha === "";
  }

  /**
   * Write `text`. Throws when the file moved on disk since it was read,
   * which is the case this whole class exists for.
   */
  async save(text: string): Promise<void> {
    const saved = await api.writeFile(this.path, text, this.sha);
    this.sha = saved.sha;
    this.baseline = text;
  }

  /** Read the file again and return the text the caller should show. */
  async reload(): Promise<string> {
    const file = await api.source(this.path);
    this.sha = file.sha;
    this.baseline = file.text;
    return file.text;
  }
}
