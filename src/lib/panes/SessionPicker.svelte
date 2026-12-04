<script lang="ts">
  /**
   * Moving between sessions.
   *
   * A session is a place in the work, so moving to another one is a
   * navigation, not a setting: the address bar changes and the back button
   * works. The list is short by default — the eight most recent — and the
   * index behind it holds every session in the bundle, grouped by the
   * feature it belongs to, because a year of work is not eight rows.
   */
  import type { SessionInfo } from "../bridge";

  let {
    sessions,
    current,
    features = [],
    onpick,
  }: {
    sessions: SessionInfo[];
    current: string;
    /** `id` to title, so a group says what the feature is called. */
    features?: { id: string; title: string }[];
    onpick: (id: string) => void;
  } = $props();

  const RECENT = 8;

  /** Newest first: the date when there is one, the id otherwise. */
  const ordered = $derived(
    [...sessions].sort((a, b) => {
      const byDate = (b.started ?? "").localeCompare(a.started ?? "");
      return byDate !== 0 ? byDate : b.id.localeCompare(a.id);
    }),
  );

  const here = $derived(sessions.find((s) => s.id === current) ?? null);
  const recent = $derived(ordered.slice(0, RECENT));
  const older = $derived(ordered.slice(RECENT));

  let open = $state(false);
  let all = $state(false);

  const featureName = (id: string | null) =>
    id ? (features.find((f) => f.id === id)?.title ?? id) : "no feature";

  /** Sessions grouped by feature, in the order they appear. */
  const groups = $derived.by(() => {
    const out: { feature: string; items: SessionInfo[] }[] = [];
    for (const s of ordered) {
      const name = featureName(s.feature);
      const last = out[out.length - 1];
      if (last && last.feature === name) last.items.push(s);
      else out.push({ feature: name, items: [s] });
    }
    return out;
  });

  const when = (s: SessionInfo) => (s.started ? s.started.slice(0, 10) : s.id.slice(0, 3));

  function pick(id: string) {
    open = false;
    all = false;
    if (id !== current) onpick(id);
  }

  function close(e: PointerEvent) {
    const el = e.target as HTMLElement | null;
    if (el?.closest(".picker")) return;
    open = false;
    all = false;
  }
</script>

<svelte:window onpointerdown={close} />

<div class="picker">
  <button
    class="trigger"
    aria-haspopup="listbox"
    aria-expanded={open}
    title="Another session"
    onclick={() => (open = !open)}
  >
    <span class="label">{here?.title ?? current}</span>
    <span class="caret">▾</span>
  </button>

  {#if open}
    <div class="menu" role="listbox" aria-label="Sessions" tabindex="-1">
      {#if !all}
        {#each recent as s (s.id)}
          <button
            class="row"
            role="option"
            aria-selected={s.id === current}
            data-on={s.id === current}
            onclick={() => pick(s.id)}
          >
            <span class="title">{s.title}</span>
            <span class="meta">
              {#if s.status === "active"}<span class="dot"></span>{/if}
              {when(s)}
              {#if s.beats.length}<span class="beats">{s.beats.length} beats</span>{/if}
            </span>
          </button>
        {/each}
        {#if older.length || sessions.length > RECENT}
          <button class="more" onclick={() => (all = true)}>
            All {sessions.length} sessions →
          </button>
        {/if}
      {:else}
        <div class="index">
          {#each groups as group (group.feature + group.items[0]?.id)}
            <div class="group">
              <div class="group-name">{group.feature}</div>
              {#each group.items as s (s.id)}
                <button
                  class="row"
                  role="option"
                  aria-selected={s.id === current}
                  data-on={s.id === current}
                  onclick={() => pick(s.id)}
                >
                  <span class="title">{s.title}</span>
                  <span class="meta">
                    {when(s)}
                    {#if s.beats.length}<span class="beats">{s.beats.length} beats</span>{/if}
                  </span>
                </button>
              {/each}
            </div>
          {/each}
        </div>
        <button class="more" onclick={() => (all = false)}>← Recent</button>
      {/if}
    </div>
  {/if}
</div>

<style>
  .picker {
    position: relative;
    padding: 8px 14px 6px;
    border-bottom: 1px solid var(--line);
  }

  .trigger {
    display: flex;
    align-items: center;
    gap: 6px;
    width: 100%;
    padding: 4px 8px;
    font: 500 12px var(--sans);
    color: var(--fg);
    background: var(--paper-raised);
    border: 1px solid var(--line);
    border-radius: 6px;
    cursor: pointer;
    text-align: left;
  }
  .trigger:hover {
    border-color: var(--line-strong);
  }
  .label {
    flex: 1;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .caret {
    color: var(--muted);
    font-size: 10px;
  }

  .menu {
    position: absolute;
    top: 38px;
    left: 14px;
    right: 14px;
    z-index: 20;
    max-height: 60vh;
    overflow-y: auto;
    padding: 4px;
    background: var(--paper-raised);
    border: 1px solid var(--line-strong);
    border-radius: 8px;
    box-shadow: 0 8px 24px rgb(0 0 0 / 12%);
  }

  .row {
    display: flex;
    align-items: baseline;
    gap: 8px;
    width: 100%;
    padding: 5px 8px;
    border: 0;
    border-radius: 5px;
    background: transparent;
    font: 400 12px var(--sans);
    color: var(--fg);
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
    flex: 1;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .meta {
    display: flex;
    align-items: center;
    gap: 6px;
    font: 400 10px var(--mono);
    color: var(--muted);
    white-space: nowrap;
  }
  .dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--accent);
  }

  .more {
    display: block;
    width: 100%;
    margin-top: 2px;
    padding: 6px 8px;
    border: 0;
    border-top: 1px solid var(--line);
    background: transparent;
    font: 500 11px var(--sans);
    color: var(--muted);
    text-align: left;
    cursor: pointer;
  }
  .more:hover {
    color: var(--accent);
  }

  .index {
    display: grid;
    gap: 8px;
  }
  .group-name {
    padding: 4px 8px 2px;
    font: 600 9px var(--mono);
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--muted);
  }
</style>
