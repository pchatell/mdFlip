<!-- The tabs of the open documents (docs/style-guide.md, "Tabs"), in the
     view header from two documents on: a tablist labelled "Open
     documents", one tab per document in the order opened, the displayed
     one selected. A click shows a document; Left and Right move between
     tabs when one has the focus. The row scrolls without a scrollbar and
     keeps the displayed tab in view.
     Closing a tab arrives with its story (#92). -->
<script lang="ts">
  import { tick } from "svelte";
  import { adjacentTab, focusedTabStep, tabLabels, type OpenedDocument } from "../core";

  let {
    documents,
    displayed,
    onshow,
  }: {
    documents: readonly OpenedDocument[];
    displayed: number | null;
    onshow: (id: number) => void;
  } = $props();

  let list: HTMLDivElement | undefined = $state();

  const labels = $derived(tabLabels(documents));

  function tabOf(id: number | null): HTMLElement | null {
    return list?.querySelector<HTMLElement>(`[data-id="${String(id)}"]`) ?? null;
  }

  // The displayed tab stays in view when the row is too narrow for all.
  $effect(() => {
    tabOf(displayed)?.scrollIntoView({ block: "nearest", inline: "nearest" });
  });

  async function onkeydown(event: KeyboardEvent) {
    const step = focusedTabStep(event.key);
    const next = step === null ? null : adjacentTab({ documents, displayed, error: null }, step);
    if (next === null) {
      return;
    }
    event.preventDefault();
    onshow(next);
    await tick();
    tabOf(next)?.focus();
  }
</script>

<div class="tabs" role="tablist" aria-label="Open documents" tabindex="-1" bind:this={list}>
  {#each documents as document (document.id)}
    {@const selected = document.id === displayed}
    <button
      type="button"
      role="tab"
      class="tab"
      class:selected
      data-id={document.id}
      aria-selected={selected}
      tabindex={selected ? 0 : -1}
      title={document.path}
      onclick={() => onshow(document.id)}
      {onkeydown}
    >
      {labels.get(document.id)}
    </button>
  {/each}
</div>

<style>
  .tabs {
    display: flex;
    flex: 1;
    gap: 0.25rem;
    min-width: 0;
    margin-right: 0.5rem;
    overflow-x: auto;
    scrollbar-width: none;
  }

  .tabs::-webkit-scrollbar {
    display: none;
  }

  .tab {
    flex: 0 1 14rem;
    min-width: 6rem;
    height: 1.75rem;
    padding: 0 0.625rem;
    overflow: hidden;
    border: 0;
    border-radius: 4px;
    font: inherit;
    font-size: 0.8125rem;
    font-weight: 500;
    text-align: left;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--color-muted);
    background: none;
    cursor: pointer;
    transition:
      color 120ms ease-out,
      background 120ms ease-out;
  }

  .tab:hover,
  .tab.selected {
    color: var(--color-text);
    background: var(--color-surface);
  }

  .tab:focus-visible {
    outline: 2px solid var(--color-accent);
    outline-offset: -2px;
  }

  @media (prefers-reduced-motion: reduce) {
    .tab {
      transition: none;
    }
  }
</style>
