<script lang="ts">
  /**
   * One feature, as the story of a change.
   *
   * A feature is not a filter and not a folder. It is a reading of the same
   * code: what came before, what forced the change, what was decided, what it
   * cost. The beats below the story are the change in order, and the cast is
   * the parts it names — the two ways to walk into the system from here.
   */
  import type { FeatureDetail } from "../bridge";
  import { render, linkTarget } from "../markdown";

  let {
    featureDetail,
    onnavigate,
  }: {
    featureDetail: FeatureDetail;
    onnavigate: (id: string) => void;
  } = $props();

  const html = $derived(render(featureDetail.story, () => undefined));

  function onclick(event: MouseEvent) {
    const target = linkTarget(event);
    if (target) {
      event.preventDefault();
      onnavigate(target);
    }
  }
</script>

<article class="feature scroll">
  <header>
    <div class="kind">
      feature
      {#if featureDetail.status !== "done"}· {featureDetail.status}{/if}
    </div>
    <h1>{featureDetail.title}</h1>
    {#if featureDetail.objective}
      <p class="summary">{featureDetail.objective}</p>
    {/if}
  </header>

  <!-- eslint-disable-next-line svelte/no-at-html-tags -- markdown-it with html:false -->
  <div class="prose" role="document" onclick={onclick}>{@html html}</div>

  {#if featureDetail.beats.length}
    <section class="beats">
      <div class="kind">The change, in order</div>
      {#each featureDetail.beats as beat, i (beat.id)}
        <!-- eslint-disable-next-line svelte/no-at-html-tags -- markdown-it with html:false -->
        <div class="beat">
          <span class="n">{String(i + 1).padStart(2, "0")}</span>
          <div class="bt" role="document">{@html render(beat.text, () => undefined)}</div>
        </div>
      {/each}
    </section>
  {/if}

  {#if featureDetail.cast.length}
    <section class="cast">
      <div class="kind">What this story is made of</div>
      {#each featureDetail.cast as part (part.id)}
        <button class="part" onclick={() => onnavigate(part.id)}>
          <span class="pt">{part.title}</span>
          <span class="pk">{part.kind}</span>
        </button>
      {/each}
    </section>
  {/if}
</article>

<style>
  .feature {
    padding: 26px 28px 40px;
    max-width: 46em;
  }

  header {
    margin-bottom: 20px;
    padding-bottom: 16px;
    border-bottom: 1px solid var(--line);
  }

  h1 {
    font: 500 26px/1.2 var(--serif);
    letter-spacing: -0.01em;
    margin: 6px 0 8px;
  }

  .summary {
    margin: 0;
    font: italic 15px/1.5 var(--serif);
    color: var(--muted);
  }

  .beats,
  .cast {
    margin-top: 28px;
    padding-top: 14px;
    border-top: 1px solid var(--line);
  }

  .beat {
    display: flex;
    gap: 10px;
    margin: 12px 0;
  }

  .n {
    font: 11px var(--mono);
    color: var(--muted);
    padding-top: 3px;
  }

  .bt {
    flex: 1;
    min-width: 0;
  }

  .part {
    display: flex;
    align-items: baseline;
    gap: 8px;
    width: 100%;
    text-align: left;
    padding: 6px 8px;
    margin: 2px 0;
    border-radius: var(--r);
    transition: background 120ms;
  }
  .part:hover {
    background: var(--paper-sunken);
  }

  .pt {
    font: 13.5px var(--sans);
    color: var(--ink);
  }
  .pk {
    font: 10px var(--mono);
    color: var(--muted);
  }
</style>
