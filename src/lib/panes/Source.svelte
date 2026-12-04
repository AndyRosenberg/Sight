<script lang="ts">
  /**
   * The code pane: a header that says what is open and whether it is saved,
   * and a buffer underneath.
   *
   * The header owns the buttons because the buttons belong to the pane, not
   * to the text: `⌘S` lives in the buffer, "save" lives here, and both call
   * the same function so there is one save path and one place to see its
   * state.
   */
  import Editor from "../editor/Editor.svelte";
  import type { Buffer } from "../editor/buffer";

  let { buffer }: { buffer: Buffer } = $props();

  type Status = "clean" | "dirty" | "saving" | "saved";
  let status = $state<Status>("clean");
  let message = $state<string | null>(null);
  let editor = $state<{ actions: { save: () => void; revert: () => void } } | null>(null);

  // The line comes from the same rule the checker uses, so an anchor that
  // passes `check` is an anchor this pane can land on.
  const anchorLine = $derived(buffer.line);
  const lines = $derived(buffer.baseline.split("\n").length);

  function onstatus(next: Status, note?: string) {
    status = next;
    if (note) message = note;
    else if (next !== "dirty") message = null;
  }
</script>

<div class="source">
  <header>
    <span class="path">{buffer.path}</span>
    <!-- A failure is worth more room than a label; the symbol is already
         in the tab and in the code the failure is about. -->
    {#if buffer.symbol && !message}<span class="sym">{buffer.symbol}</span>{/if}
    <span class="meta">
      {#if message}
        <span class="warn" title={message}>{message}</span>
      {:else if status === "dirty"}
        <span class="dirty">unsaved</span>
      {:else if status === "saving"}
        <span class="muted">saving…</span>
      {:else if status === "saved"}
        <span class="muted">saved</span>
      {:else}
        <span class="muted">{lines} lines</span>
      {/if}
    </span>
    <button
      class="act"
      onclick={() => editor?.actions.revert()}
      title={status === "dirty" ? "Discard changes" : "Read the file again from disk"}
    >
      {status === "dirty" ? "revert" : "reload"}
    </button>
    <button class="act primary" onclick={() => editor?.actions.save()} title="Save (⌘S)">
      save
    </button>
  </header>
  <Editor bind:this={editor} {buffer} {anchorLine} {onstatus} />
</div>

<style>
  .source {
    display: flex;
    flex-direction: column;
    min-height: 0;
    flex: 1;
  }

  header {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 8px 12px 8px 16px;
    border-bottom: 1px solid var(--line);
    background: var(--paper-raised);
  }

  .path {
    font: 12px var(--mono);
    color: var(--ink-soft);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    flex: 1;
    min-width: 0;
  }
  .sym {
    font: 11px var(--mono);
    color: var(--accent);
    flex: none;
  }
  .meta {
    font: 10.5px var(--mono);
    flex: none;
  }
  .muted {
    color: var(--muted);
  }
  .dirty {
    color: #96602a;
  }
  .warn {
    color: var(--danger);
    max-width: 320px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    display: inline-block;
  }

  .act {
    font: 11px var(--sans);
    padding: 3px 9px;
    border-radius: 5px;
    border: 1px solid var(--line);
    color: var(--muted);
    background: transparent;
    flex: none;
  }
  .act:hover {
    color: var(--ink);
    border-color: var(--ink-soft);
  }
  .act.primary {
    border-color: var(--line);
    color: var(--ink-soft);
  }
  .act.primary:hover {
    color: var(--accent);
    border-color: var(--accent);
  }
</style>
