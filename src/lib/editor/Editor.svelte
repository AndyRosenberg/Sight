<script lang="ts">
  /**
   * The code layer, and the only place Sight writes to a file.
   *
   * It is a real buffer: undo, search, bracket matching, indentation, and
   * a grammar chosen by extension. The one thing it does that a plain
   * editor does not is carry a fingerprint of what it was opened with, so
   * a save is refused when the file moved on disk — an agent writing the
   * same file while you read it is the normal case here, not the odd one.
   */
  import { onDestroy, onMount } from "svelte";
  import { EditorState, Compartment } from "@codemirror/state";
  import { EditorView, keymap, lineNumbers, highlightActiveLine, highlightActiveLineGutter, drawSelection, rectangularSelection, crosshairCursor } from "@codemirror/view";
  import { defaultKeymap, history, historyKeymap, indentWithTab } from "@codemirror/commands";
  import { bracketMatching, indentOnInput, foldGutter, foldKeymap, indentUnit } from "@codemirror/language";
  import { searchKeymap, highlightSelectionMatches } from "@codemirror/search";
  import type { Buffer } from "../editor/buffer";
  import { grammarFor } from "../editor/grammar";
  import { skin } from "../editor/theme";

  let {
    buffer,
    anchorLine = null,
    onstatus = () => {},
  }: {
    buffer: Buffer;
    anchorLine?: number | null;
    /** `dirty`, `saving`, `saved`, or a message to show as a failure. */
    onstatus?: (state: "clean" | "dirty" | "saving" | "saved", message?: string) => void;
  } = $props();

  let host = $state<HTMLDivElement | null>(null);
  let view: EditorView | null = null;
  let grammar = new Compartment();

  function mount() {
    if (!host) return;
    view?.destroy();
    view = new EditorView({
      parent: host,
      state: EditorState.create({
        doc: buffer.baseline,
        extensions: [
          lineNumbers(),
          highlightActiveLineGutter(),
          highlightActiveLine(),
          foldGutter(),
          drawSelection(),
          rectangularSelection(),
          crosshairCursor(),
          highlightSelectionMatches(),
          bracketMatching(),
          indentOnInput(),
          indentUnit.of("  "),
          history(),
          // Save is bound before the default map so it wins, and it is the
          // only shortcut here that touches the disk.
          keymap.of([
            {
              key: "Mod-s",
              preventDefault: true,
              run: () => {
                void save();
                return true;
              },
            },
            ...searchKeymap,
            ...foldKeymap,
            ...historyKeymap,
            ...defaultKeymap,
            indentWithTab,
          ]),
          grammar.of(grammarFor(buffer.path)),
          skin,
          EditorView.updateListener.of((update) => {
            if (update.docChanged) onstatus("dirty");
          }),
        ],
      }),
    });
    revealAnchor();
  }

  /** Open the file where the anchor points, not at line one. */
  function revealAnchor() {
    if (!view || !anchorLine) return;
    const line = view.state.doc.line(Math.min(anchorLine, view.state.doc.lines));
    view.dispatch({
      selection: { anchor: line.from },
      // `x: start` matters: a long file left scrolled halfway across is a
      // file you have to hunt for the beginning of.
      effects: EditorView.scrollIntoView(line.from, { y: "center", x: "start" }),
    });
  }

  async function save() {
    if (!view) return;
    if (buffer.planned) {
      onstatus("dirty", "nothing to save: this file is planned");
      return;
    }
    onstatus("saving");
    try {
      await buffer.save(view.state.doc.toString());
      onstatus("saved");
    } catch (e) {
      onstatus("dirty", String(e instanceof Error ? e.message : e));
    }
  }

  /**
   * Discard, or re-read.
   *
   * With nothing to discard the same button is the way back from a refused
   * save: the file moved under us, so the only honest thing is to read it
   * again rather than to overwrite whatever an agent just wrote.
   */
  function revert() {
    if (!view) return;
    if (view.state.doc.toString() === buffer.baseline) {
      void reload();
      return;
    }
    view.dispatch({ changes: { from: 0, to: view.state.doc.length, insert: buffer.baseline } });
    onstatus("clean");
  }

  async function reload() {
    try {
      const fresh = await buffer.reload();
      view?.dispatch({ changes: { from: 0, to: view?.state.doc.length ?? 0, insert: fresh } });
      revealAnchor();
      onstatus("clean");
    } catch (e) {
      onstatus("dirty", String(e instanceof Error ? e.message : e));
    }
  }

  onMount(mount);
  onDestroy(() => view?.destroy());

  // A new file replaces the buffer; the same file re-read does not, or
  // every save would throw away the cursor.
  $effect(() => {
    void buffer.path;
    queueMicrotask(mount);
  });

  $effect(() => {
    if (!view) return;
    view.dispatch({ effects: grammar.reconfigure(grammarFor(buffer.path)) });
  });

  $effect(() => {
    void anchorLine;
    revealAnchor();
  });

  // Exposed for the pane header, which owns the buttons.
  export const actions = { save, revert };
</script>

<div class="host" bind:this={host}></div>

<style>
  .host {
    flex: 1;
    min-height: 0;
    overflow: hidden;
    background: var(--paper-raised);
  }
  .host :global(.cm-editor) {
    height: 100%;
  }
</style>
