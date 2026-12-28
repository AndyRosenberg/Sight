<script lang="ts">
  import type { FeatureDetail, NodeDetail, WalkthroughStep } from "../bridge";
  import { render, linkTarget } from "../markdown";

  let {
    feature,
    current,
    onstep,
    onanchor,
    onconnection,
    detail,
  }: {
    feature: FeatureDetail;
    current: string | null;
    onstep: (id: string) => void;
    onanchor: (path: string, symbol: string | null, line?: number | null) => void;
    onconnection: (from: string, to: string, kind: string) => void;
    detail: NodeDetail | null;
  } = $props();

  const steps = $derived(feature.walkthrough);
  const index = $derived(Math.max(0, steps.findIndex((step) => step.node.id === current)));
  const step = $derived<WalkthroughStep | null>(steps[index] ?? null);
  const beatHtml = $derived(step?.beat ? render(step.beat.text, () => undefined) : null);
  const storyHtml = $derived(detail && detail.id === step?.node.id ? render(detail.story, () => undefined) : null);

  function go(delta: number) {
    const next = steps[index + delta];
    if (next) onstep(next.node.id);
  }

  function onclick(event: MouseEvent) {
    const target = linkTarget(event);
    if (target) {
      event.preventDefault();
      onstep(target);
    }
  }
</script>

<svelte:window onclick={onclick} />

<article class="walkthrough scroll">
  <header class="intro">
    <div class="kind">guided reading · {feature.title}</div>
    <h1>{feature.title}</h1>
    <p>{feature.objective}</p>
  </header>

  {#if steps.length === 0}
    <div class="empty">
      <p>This feature has no map yet.</p>
      <p>Add nodes to <code>map.toml</code> to give the story a reading order.</p>
    </div>
  {:else}
    <nav class="steps" aria-label="Feature reading order">
      {#each steps as item, i (item.node.id)}
        <button
          class:current={i === index}
          aria-current={i === index ? "step" : undefined}
          onclick={() => onstep(item.node.id)}
        >
          <span class="number">{String(i + 1).padStart(2, "0")}</span>
          <span class="step-title">{item.node.title}</span>
          {#if item.beat}<span class="beat-mark">beat</span>{/if}
        </button>
      {/each}
    </nav>

    {#if step}
      <section class="current-step" aria-live="polite">
        <div class="step-heading">
          <span class="kind">step {index + 1} of {steps.length}</span>
          <span class="node-kind">{step.node.kind}</span>
        </div>
        <h2>{step.node.title}</h2>
        <p class="summary">{step.summary}</p>

        {#if step.beat}
          <div class="beat">
            <div class="kind">beat · {step.beat.id}</div>
            <!-- eslint-disable-next-line svelte/no-at-html-tags -- markdown-it with html:false -->
            <div class="prose" role="document">{@html beatHtml}</div>
          </div>
        {/if}

        {#if storyHtml}
          <details class="node-story">
            <summary>Why this part exists</summary>
            <!-- eslint-disable-next-line svelte/no-at-html-tags -- markdown-it with html:false -->
            <div class="prose" role="document">{@html storyHtml}</div>
          </details>
        {/if}

        {#if step.connections.length}
          <section class="connections">
            <div class="kind">How this connects</div>
            {#each step.connections as connection (`${connection.from}|${connection.to}|${connection.kind}`)}
              <button
                class="connection"
                onclick={() => onconnection(connection.from, connection.to, connection.kind)}
              >
                <span class="relation">{connection.from_title} <b>{connection.kind}</b> {connection.to_title}</span>
                {#if connection.label}<span class="label">{connection.label}</span>{/if}
                {#if connection.when}<span class="when">{connection.when}</span>{/if}
              </button>
            {/each}
          </section>
        {/if}

        <section class="anchors">
          <div class="kind">Read the code</div>
          {#each step.anchors as anchor (anchor.path + (anchor.symbol ?? ""))}
            <button class="anchor" onclick={() => onanchor(anchor.path, anchor.symbol, anchor.line)}>
              <span class="path">{anchor.path}</span>
              {#if anchor.symbol}<span class="symbol">{anchor.symbol}</span>{/if}
              {#if anchor.planned}<span class="planned">planned</span>{/if}
            </button>
          {:else}
            <p class="none">This part has no code anchor yet.</p>
          {/each}
        </section>

        <footer class="pager">
          <button onclick={() => go(-1)} disabled={index === 0}>← Previous</button>
          <span>{index + 1} / {steps.length}</span>
          <button class="next" onclick={() => go(1)} disabled={index === steps.length - 1}>Next →</button>
        </footer>
      </section>
    {/if}
  {/if}
</article>

<style>
  .walkthrough {
    height: 100%;
    padding: 22px 24px 32px;
    background: var(--paper);
  }
  .intro {
    padding-bottom: 16px;
    border-bottom: 1px solid var(--line);
  }
  h1 {
    margin: 5px 0 7px;
    font: 500 24px/1.2 var(--serif);
    letter-spacing: -0.01em;
  }
  .intro p {
    margin: 0;
    color: var(--muted);
    font: 14px/1.5 var(--serif);
  }
  .steps {
    display: flex;
    gap: 4px;
    overflow-x: auto;
    padding: 12px 0;
    border-bottom: 1px solid var(--line);
  }
  .steps button {
    display: flex;
    align-items: center;
    gap: 5px;
    flex: none;
    padding: 5px 7px;
    border: 1px solid transparent;
    border-radius: 5px;
    color: var(--muted);
    font-size: 11px;
  }
  .steps button:hover {
    background: var(--paper-sunken);
    color: var(--ink);
  }
  .steps button.current {
    border-color: var(--accent);
    background: var(--accent-soft);
    color: var(--accent);
  }
  .number {
    font: 10px var(--mono);
  }
  .step-title {
    max-width: 110px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .beat-mark {
    font: 9px var(--mono);
    text-transform: uppercase;
  }
  .current-step {
    padding-top: 20px;
  }
  .step-heading {
    display: flex;
    justify-content: space-between;
    gap: 10px;
  }
  .node-kind {
    color: var(--muted);
    font: 10px var(--mono);
  }
  h2 {
    margin: 7px 0 5px;
    font: 500 25px/1.2 var(--serif);
  }
  .summary {
    margin: 0 0 20px;
    color: var(--muted);
    font: italic 14px/1.5 var(--serif);
  }
  .beat {
    padding: 14px 16px;
    border-left: 2px solid var(--accent);
    background: var(--paper-raised);
  }
  .prose {
    font: 15px/1.65 var(--serif);
    color: var(--ink-soft);
  }
  .prose :global(p) {
    margin: 0 0 0.8em;
  }
  .prose :global(a) {
    color: var(--accent);
    cursor: pointer;
  }
  .node-story {
    margin-top: 18px;
    border-top: 1px solid var(--line);
    padding-top: 12px;
  }
  .node-story summary {
    cursor: pointer;
    color: var(--ink-soft);
    font-size: 12px;
  }
  .node-story .prose {
    margin-top: 12px;
  }
  .connections,
  .anchors {
    margin-top: 22px;
    padding-top: 14px;
    border-top: 1px solid var(--line);
  }
  .connection,
  .anchor {
    display: block;
    width: 100%;
    padding: 8px 0;
    text-align: left;
  }
  .connection:hover .relation,
  .anchor:hover .path,
  .anchor:hover .symbol {
    color: var(--accent);
  }
  .relation {
    display: block;
    color: var(--ink-soft);
    font-size: 12px;
  }
  .relation b {
    color: var(--accent);
    font-weight: 500;
  }
  .label,
  .when {
    display: block;
    margin-top: 3px;
    color: var(--muted);
    font: 11px/1.4 var(--serif);
  }
  .path,
  .symbol {
    display: block;
    overflow-wrap: anywhere;
    font: 11px/1.5 var(--mono);
  }
  .path {
    color: var(--ink-soft);
  }
  .symbol {
    color: var(--accent);
  }
  .planned,
  .none {
    color: var(--muted);
    font-size: 11px;
  }
  .pager {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    margin-top: 24px;
    padding-top: 14px;
    border-top: 1px solid var(--line);
  }
  .pager button {
    padding: 7px 10px;
    border: 1px solid var(--line);
    border-radius: 5px;
    color: var(--ink-soft);
    background: var(--paper-raised);
  }
  .pager button.next {
    border-color: var(--accent);
    color: var(--accent);
  }
  .pager button:disabled {
    opacity: 0.35;
    cursor: default;
  }
  .pager span {
    color: var(--muted);
    font: 10px var(--mono);
  }
  .empty {
    padding: 24px 0;
    color: var(--muted);
    font: 14px/1.6 var(--serif);
  }
</style>
