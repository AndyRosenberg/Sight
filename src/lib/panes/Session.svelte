<script lang="ts">
  import type { SessionInfo } from "../bridge";
  import { render } from "../markdown";

  /**
   * A session is the answer to "how did we get here".
   *
   * A node story explains a state. A session explains a sequence, which is
   * the thing a diff cannot say and a commit message flattens. The beats are
   * the moments where the work changed direction, and they are optional: a
   * session with a good story and no beats is better than one that
   * timestamps every keystroke.
   */
  let { session }: { session: SessionInfo } = $props();

  const html = $derived(session.story ? render(session.story, () => undefined) : null);
</script>

<article class="session scroll">
  <header>
    <div class="kind">
      session · {session.status}
      {#if session.actor}· {session.actor}{/if}
      {#if session.base}· from {session.base}{/if}
    </div>
    <h1>{session.title}</h1>
  </header>

  {#if html}
    <!-- eslint-disable-next-line svelte/no-at-html-tags -- markdown-it with html:false -->
    <div class="prose" role="document">{@html html}</div>
  {:else}
    <p class="none">
      No story yet. A session without one is a branch name: it says where the work happened and
      nothing about why.
    </p>
  {/if}

  {#if session.beats.length}
    <section class="beats">
      <div class="kind">Moments</div>
      {#each session.beats as beat (beat.id)}
        <div class="beat">
          <div class="beat-id">{beat.id}</div>
          <!-- eslint-disable-next-line svelte/no-at-html-tags -- markdown-it with html:false -->
          <div class="beat-text">{@html render(beat.text, () => undefined)}</div>
        </div>
      {/each}
    </section>
  {/if}

  <section class="where">
    <div class="kind">Files</div>
    <p class="path">{session.dir}</p>
    {#if session.feature}
      <p class="path">feature {session.feature}</p>
    {/if}
  </section>
</article>

<style>
  .session {
    padding: 26px 30px 40px;
    overflow-y: auto;
    height: 100%;
  }
  header {
    border-bottom: 1px solid var(--line);
    padding-bottom: 14px;
    margin-bottom: 20px;
  }
  .kind {
    font: 10px var(--mono);
    letter-spacing: 0.1em;
    text-transform: uppercase;
    color: var(--muted);
    margin-bottom: 6px;
  }
  h1 {
    font: 500 21px/1.3 var(--serif);
    margin: 0;
    color: var(--ink);
  }
  .prose {
    font: 15px/1.72 var(--serif);
    color: var(--ink-soft);
  }
  .prose :global(h2) {
    font: 500 13px var(--sans);
    letter-spacing: 0.02em;
    color: var(--ink);
    margin: 22px 0 8px;
  }
  .none {
    font: 13px/1.6 var(--sans);
    color: var(--muted);
    background: var(--paper-sunken);
    border-radius: 8px;
    padding: 12px 14px;
  }
  .beats {
    margin-top: 26px;
    padding-top: 16px;
    border-top: 1px solid var(--line);
  }
  .beat {
    display: grid;
    grid-template-columns: 68px 1fr;
    gap: 10px;
    margin-bottom: 12px;
  }
  .beat-id {
    font: 10.5px var(--mono);
    color: var(--muted);
    padding-top: 3px;
  }
  .beat-text {
    font: 13.5px/1.6 var(--serif);
    color: var(--ink-soft);
  }
  .where {
    margin-top: 26px;
    padding-top: 16px;
    border-top: 1px solid var(--line);
  }
  .path {
    font: 11.5px var(--mono);
    color: var(--muted);
    word-break: break-all;
    margin: 0 0 4px;
  }
</style>
