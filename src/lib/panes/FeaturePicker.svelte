<script lang="ts">
  /**
   * Which story you are reading.
   *
   * A feature is a reading of the same code, so flipping between them is not
   * a filter — it changes which boxes the map lights, which walk it offers,
   * and what the reading pane says when nothing is selected. That is a
   * place, not a setting, so the address bar records it and the back button
   * returns to the reading you left.
   */
  import type { FeatureInfo } from "../bridge";

  let {
    features,
    current,
    onpick,
  }: {
    features: FeatureInfo[];
    current: string | null;
    onpick: (id: string | null) => void;
  } = $props();

  const here = $derived(features.find((f) => f.id === current) ?? null);

  let open = $state(false);

  function pick(id: string | null) {
    open = false;
    onpick(id);
  }

  function close(e: PointerEvent) {
    const el = e.target as HTMLElement | null;
    if (el?.closest(".picker")) return;
    open = false;
  }
</script>

<svelte:window onpointerdown={close} />

<div class="picker">
  <button
    class="trigger"
    aria-haspopup="listbox"
    aria-expanded={open}
    title={here?.objective ?? "The story you are reading"}
    onclick={() => (open = !open)}
  >
    <span class="label">{here?.title ?? "the whole system"}</span>
    {#if features.length > 1}<span class="caret">▾</span>{/if}
  </button>

  {#if open && features.length > 1}
    <div class="menu" role="listbox" aria-label="Features">
      <button
        class="row"
        role="option"
        aria-selected={current === null}
        data-on={current === null}
        onclick={() => pick(null)}
      >
        <span class="title">the whole system</span>
        <span class="meta">no story</span>
        <span class="objective">Every box, with nothing dimmed and no change marked.</span>
      </button>
      {#each features as f (f.id)}
        <button
          class="row"
          role="option"
          aria-selected={f.id === current}
          data-on={f.id === current}
          onclick={() => pick(f.id)}
        >
          <span class="title">{f.title}</span>
          <span class="meta">{f.status}</span>
          {#if f.objective}<span class="objective">{f.objective}</span>{/if}
        </button>
      {/each}
    </div>
  {/if}
</div>

<style>
  .picker {
    position: relative;
    flex: none;
  }

  .trigger {
    display: flex;
    align-items: center;
    gap: 5px;
    max-width: 22em;
    padding: 3px 9px;
    border: 1px solid var(--line);
    border-radius: 999px;
    background: var(--paper-sunken);
    font: 500 11.5px var(--sans);
    color: var(--ink-soft);
    cursor: pointer;
  }
  .trigger:hover {
    border-color: var(--line-strong);
    color: var(--ink);
  }
  .label {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .caret {
    color: var(--muted);
    font-size: 9px;
  }

  .menu {
    position: absolute;
    top: 28px;
    left: 0;
    z-index: 30;
    width: 26em;
    max-height: 60vh;
    overflow-y: auto;
    padding: 4px;
    background: var(--paper-raised);
    border: 1px solid var(--line-strong);
    border-radius: 8px;
    box-shadow: 0 8px 24px rgb(0 0 0 / 12%);
  }

  .row {
    display: grid;
    grid-template-columns: 1fr auto;
    gap: 2px 8px;
    width: 100%;
    padding: 6px 8px;
    border: 0;
    border-radius: 5px;
    background: transparent;
    text-align: left;
    cursor: pointer;
  }
  .row:hover {
    background: var(--paper-sunken);
  }
  .row[data-on="true"] {
    color: var(--accent);
  }
  .title {
    font: 500 12.5px var(--sans);
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .meta {
    font: 400 10px var(--mono);
    color: var(--muted);
  }
  .objective {
    grid-column: 1 / -1;
    font: 400 11.5px/1.35 var(--serif);
    color: var(--muted);
  }
</style>
