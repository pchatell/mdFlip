<!-- The tabs of the open documents (docs/style-guide.md, "Tabs"), in the
     view header from two documents on: a tablist labelled "Open
     documents", one tab per document in the order opened, the displayed
     one selected. A click shows a document; Left and Right move between
     tabs when one has the focus. The close button, shown on the displayed
     tab and on hover, and a middle click close a tab (#92); Ctrl+W is
     handled by the window. A tab with unsaved changes shows a `•` in
     place of its close button, which comes back on hover, and its label
     adds "unsaved changes" (#10). The row scrolls without a scrollbar and keeps
     the displayed tab in view. -->
<script lang="ts">
  import { tick } from "svelte";
  import {
    adjacentTab,
    focusedTabStep,
    tabLabels,
    unsavedLabel,
    type OpenedDocument,
  } from "../core";
  import Icon from "./icons/Icon.svelte";

  let {
    documents,
    displayed,
    unsaved = new Set(),
    onshow,
    onclose,
  }: {
    documents: readonly OpenedDocument[];
    displayed: number | null;
    /** The ids of the tabs with unsaved changes. */
    unsaved?: ReadonlySet<number>;
    onshow: (id: number) => void;
    onclose: (id: number) => void;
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

  /** The middle button: it closes a tab. */
  const middle = 1;

  function onauxclick(event: MouseEvent, id: number) {
    if (event.button === middle) {
      event.preventDefault();
      onclose(id);
    }
  }

  /** Keeps the middle button from starting the autoscroll of the row. */
  function onmousedown(event: MouseEvent) {
    if (event.button === middle) {
      event.preventDefault();
    }
  }
</script>

<div class="tabs" role="tablist" aria-label="Open documents" bind:this={list}>
  {#each documents as document (document.id)}
    {@const selected = document.id === displayed}
    {@const label = labels.get(document.id)}
    {@const dirty = unsaved.has(document.id)}
    <div
      class="tab"
      class:selected
      class:unsaved={dirty}
      role="presentation"
      onauxclick={(event) => onauxclick(event, document.id)}
      {onmousedown}
    >
      <button
        type="button"
        role="tab"
        class="label"
        data-id={document.id}
        aria-selected={selected}
        aria-label={dirty ? unsavedLabel(label ?? document.fileName, true) : undefined}
        tabindex={selected ? 0 : -1}
        title={document.path}
        onclick={() => onshow(document.id)}
        {onkeydown}
      >
        {label}
      </button>
      <!-- Out of the Tab order: the keyboard closes with Ctrl+W. -->
      <button
        type="button"
        class="close"
        aria-label={`Close ${label ?? document.fileName}`}
        title="Close (Ctrl+W)"
        tabindex="-1"
        onclick={() => onclose(document.id)}
      >
        <span class="cross"><Icon name="x" size={12} /></span>
        {#if dirty}
          <span class="dot" aria-hidden="true">•</span>
        {/if}
      </button>
    </div>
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
    position: relative;
    display: flex;
    flex: 0 1 14rem;
    align-items: center;
    min-width: 6rem;
    height: 1.75rem;
    border-radius: 4px;
    color: var(--color-muted);
    transition:
      color 120ms ease-out,
      background 120ms ease-out;
  }

  .tab:hover,
  .tab.selected {
    color: var(--color-text);
    background: var(--color-surface);
  }

  .label {
    flex: 1;
    min-width: 0;
    height: 100%;
    padding: 0 1.75rem 0 0.625rem;
    overflow: hidden;
    border: 0;
    border-radius: 4px;
    font: inherit;
    font-size: 0.8125rem;
    font-weight: 500;
    text-align: left;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: inherit;
    background: none;
    cursor: pointer;
  }

  .label:focus-visible {
    outline: 2px solid var(--color-accent);
    outline-offset: -2px;
  }

  /* Shown on the displayed tab and on hover; transparent, not hidden, so
     that it stays in place under the pointer. */
  .close {
    position: absolute;
    right: 0.25rem;
    display: grid;
    place-items: center;
    width: 1.25rem;
    height: 1.25rem;
    padding: 0;
    border: 0;
    border-radius: 4px;
    color: var(--color-muted);
    background: none;
    cursor: pointer;
    opacity: 0;
  }

  .tab:hover .close,
  .tab.selected .close {
    opacity: 1;
  }

  /* Unsaved changes: a `•` in place of the cross, which comes back on
     hover. */
  .cross,
  .dot {
    display: grid;
    grid-area: 1 / 1;
    place-items: center;
  }

  .tab.unsaved .close {
    opacity: 1;
  }

  .tab.unsaved:not(:hover) .cross,
  .tab.unsaved:hover .dot {
    visibility: hidden;
  }

  .close:hover {
    color: var(--color-text);
    background: var(--color-code-background);
  }

  @media (prefers-reduced-motion: reduce) {
    .tab {
      transition: none;
    }
  }
</style>
