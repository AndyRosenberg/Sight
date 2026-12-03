<script lang="ts">
  import * as api from "../bridge";

  /**
   * The command line, offered where it is useful.
   *
   * The app and the command are the same program, so this is not "install
   * software" — it is pointing a name at a file that shipped with the app.
   * It says what it found, what it wrote, and the one line a shell needs
   * if the folder is not searched yet. Nothing edits a profile.
   */
  let { compact = false }: { compact?: boolean } = $props();

  let status = $state<api.CliStatus | null>(null);
  let busy = $state(false);
  let failure = $state<string | null>(null);

  // Asked on mount and again whenever the window comes back to the front,
  // because the other way to do this is a terminal, and a pane that kept
  // saying "not on your path" after you had just installed it would be
  // telling you about a world that no longer exists.
  $effect(() => {
    if (!api.inTauri) return;
    const ask = () => api.cliStatus().then((s) => (status = s)).catch(() => {});
    ask();
    window.addEventListener("focus", ask);
    return () => window.removeEventListener("focus", ask);
  });

  async function install() {
    busy = true;
    failure = null;
    try {
      status = await api.installCli();
    } catch (e) {
      failure = String(e);
    } finally {
      busy = false;
    }
  }

  // The app runs with the desktop's PATH, not the shell's, so "is it on the
  // path" is a question it cannot answer. What it can answer is whether the
  // link it wrote is there — which is the thing the button just did.
  const ready = $derived(!!(status?.linked || status?.found));
</script>

{#if api.inTauri}
  <div class="cli" class:compact>
    <div class="row">
      <span class="dot" data-ready={ready}></span>
      <span class="what">
        {#if ready}
          <code>sight</code> is on your path
        {:else}
          <code>sight</code> is not on your path
        {/if}
      </span>
      {#if !ready}
        <button class="act" onclick={install} disabled={busy}>
          {busy ? "Linking…" : "Add it"}
        </button>
      {/if}
    </div>

    {#if status}
      <p class="where">{status.target}</p>
      {#if !status.target_on_path}
        <p class="hint">
          If your terminal does not find <code>sight</code>, add this line to your profile and
          open a new terminal:
        </p>
        <pre>{status.path_line}</pre>
      {/if}
    {/if}

    {#if failure}<p class="bad">{failure}</p>{/if}

    {#if !compact}
      <p class="hint">
        The command does what the app does: <code>sight check</code> validates a bundle,
        <code>sight serve</code> answers the same questions over HTTP, and <code>sight app</code>
        opens this window on a folder.
      </p>
    {/if}
  </div>
{/if}

<style>
  .cli {
    margin: 22px 0 0;
    padding: 14px 16px;
    border: 1px solid var(--line);
    border-radius: 8px;
    background: var(--paper-raised);
  }
  .compact {
    margin: 0;
    padding: 0;
    border: none;
    background: none;
  }

  .row {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--line-strong);
    flex: none;
  }
  .dot[data-ready="true"] {
    background: #4a6b3a;
  }

  .what {
    font: 13px var(--sans);
    color: var(--ink-soft);
  }
  code {
    font: 12.5px var(--mono);
    background: var(--paper-sunken);
    padding: 1px 5px;
    border-radius: 3px;
  }

  .act {
    margin-left: auto;
    font: 11.5px var(--sans);
    color: var(--accent);
    border: 1px solid var(--accent);
    background: var(--accent-soft);
    border-radius: 5px;
    padding: 3px 10px;
    cursor: pointer;
  }
  .act:disabled {
    opacity: 0.5;
  }

  .where {
    font: 10.5px var(--mono);
    color: var(--muted);
    margin: 8px 0 0;
    overflow-wrap: anywhere;
  }
  .hint {
    font: 12px/1.55 var(--sans);
    color: var(--muted);
    margin: 8px 0 0;
  }
  pre {
    font: 11px var(--mono);
    background: var(--paper-sunken);
    padding: 8px 10px;
    border-radius: 5px;
    overflow: auto;
    margin: 6px 0 0;
  }
  .bad {
    font: 12px var(--mono);
    color: var(--danger);
    margin: 8px 0 0;
  }
</style>
