<script lang="ts">
  import type { Slice, SliceNode } from "../bridge";

  /**
   * Filters dim, they never hide.
   *
   * A filter that removed nodes would turn "the whole system is always
   * visible" into a promise with an asterisk, and the reader would have no
   * way to tell a small system from a filtered one. Dimming keeps the
   * shape and moves the attention, which is what a reader actually wants.
   */
  let {
    data,
    match,
    onchange,
  }: { data: Slice; match: Set<string> | null; onchange: (next: Set<string> | null) => void } =
    $props();

  let text = $state("");
  let kinds = $state<string[]>([]);
  let states = $state<string[]>([]);
  let folder = $state("");

  const kindList = $derived(
    [...new Set(data.nodes.map((n) => n.kind))].sort((a, b) => a.localeCompare(b)),
  );
  const stateList = $derived(
    [...new Set(data.nodes.map((n) => n.state))].filter((s) => s !== "unchanged").sort(),
  );

  function matches(n: SliceNode): boolean {
    if (kinds.length > 0 && !kinds.includes(n.kind)) return false;
    if (states.length > 0 && !states.includes(n.state)) return false;
    if (folder.trim() && !n.path.toLowerCase().includes(folder.trim().toLowerCase())) return false;
    if (text.trim()) {
      const needle = text.trim().toLowerCase();
      if (!n.title.toLowerCase().includes(needle) && !n.id.toLowerCase().includes(needle)) {
        return false;
      }
    }
    return true;
  }

  const active = $derived(kinds.length > 0 || states.length > 0 || !!text.trim() || !!folder.trim());

  $effect(() => {
    // Reading the four inputs here is what makes this rerun when any of
    // them changes; the guard keeps an inactive filter from dimming all.
    const live = active;
    void kinds;
    void states;
    void text;
    void folder;
    void data;
    if (!live) {
      onchange(null);
      return;
    }
    const next = new Set<string>();
    for (const n of data.nodes) if (matches(n)) next.add(n.id);
    onchange(next);
  });

  function toggle(list: string[], value: string): string[] {
    return list.includes(value) ? list.filter((v) => v !== value) : [...list, value];
  }

  function clear() {
    text = "";
    folder = "";
    kinds = [];
    states = [];
  }

  const hitCount = $derived(match === null ? data.nodes.length : match.size);
</script>

<div class="filters">
  <input
    class="text"
    type="search"
    placeholder="Filter by name or id"
    bind:value={text}
    spellcheck="false"
  />
  <input class="folder" type="search" placeholder="Files under…" bind:value={folder} spellcheck="false" />

  {#if kindList.length > 1}
    <div class="chips">
      {#each kindList as kind (kind)}
        <button class="chip" data-on={kinds.includes(kind)} onclick={() => (kinds = toggle(kinds, kind))}>
          {kind}
        </button>
      {/each}
    </div>
  {/if}

  {#if stateList.length > 0}
    <div class="chips">
      {#each stateList as state (state)}
        <button
          class="chip"
          data-on={states.includes(state)}
          data-state={state}
          onclick={() => (states = toggle(states, state))}
        >
          {state}
        </button>
      {/each}
    </div>
  {/if}

  {#if active}
    <div class="tally">
      <span>{hitCount} of {data.nodes.length}</span>
      <button class="clear" onclick={clear}>clear</button>
    </div>
  {/if}
</div>

<style>
  .filters {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 14px;
    border-bottom: 1px solid var(--line);
    background: var(--paper-raised);
    flex-wrap: wrap;
  }

  input {
    font: 11.5px var(--mono);
    color: var(--ink);
    background: var(--paper);
    border: 1px solid var(--line);
    border-radius: 5px;
    padding: 4px 8px;
    outline: none;
    min-width: 0;
  }
  input.text {
    flex: 1 1 180px;
  }
  input.folder {
    flex: 0 1 150px;
  }
  input:focus {
    border-color: var(--accent);
  }
  input::placeholder {
    color: var(--muted);
  }

  .chips {
    display: flex;
    gap: 4px;
    flex-wrap: wrap;
  }

  .chip {
    font: 10.5px var(--sans);
    color: var(--muted);
    background: transparent;
    border: 1px solid var(--line);
    border-radius: 999px;
    padding: 2px 8px;
    cursor: pointer;
  }
  .chip:hover {
    border-color: var(--line-strong);
    color: var(--ink-soft);
  }
  .chip[data-on="true"] {
    color: var(--accent);
    border-color: var(--accent);
    background: var(--accent-soft);
  }
  .chip[data-state="added"] {
    color: #4a6b3a;
  }
  .chip[data-state="changed"] {
    color: #96602a;
  }
  .chip[data-state="removed"] {
    color: #9a3b32;
  }

  .tally {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-left: auto;
    font: 10.5px var(--mono);
    color: var(--muted);
  }

  .clear {
    font: 10.5px var(--sans);
    color: var(--muted);
    background: none;
    border: none;
    text-decoration: underline;
    cursor: pointer;
    padding: 0;
  }
  .clear:hover {
    color: var(--ink);
  }
</style>
