<!-- Root view: the Open and Recent files buttons, the preview of the document
     with its links, and an error banner.
     The editor and the mode toggle arrive with their stories. -->
<script lang="ts">
  import {
    afterFollow,
    afterOpen,
    afterRecentOpen,
    anchorTarget,
    emptyScreen,
    type Screen,
  } from "../core";
  import type { DocumentGateway } from "../gateways";
  import RecentFilesMenu from "./RecentFilesMenu.svelte";

  let { gateway }: { gateway: DocumentGateway } = $props();

  let screen: Screen = $state(emptyScreen);
  let opening = $state(false);

  async function open() {
    opening = true;
    try {
      screen = afterOpen(screen, await gateway.openDocument());
    } finally {
      opening = false;
    }
  }

  async function openRecent(path: string) {
    opening = true;
    try {
      screen = afterRecentOpen(screen, await gateway.openRecentFile(path));
    } finally {
      opening = false;
    }
  }

  /** The link of the preview an event happened on, if any. */
  function linkOf(event: MouseEvent): HTMLAnchorElement | null {
    const target = event.target instanceof Element ? event.target.closest("a") : null;
    return target && event.currentTarget instanceof Element && event.currentTarget.contains(target)
      ? target
      : null;
  }

  /**
   * Every link of the preview is handled here, so the webview never
   * navigates (ADR 0010): an anchor scrolls to its heading, any other link
   * goes to the backend, which decides what it may open.
   */
  async function followLink(event: MouseEvent) {
    const link = linkOf(event);
    if (!link) {
      return;
    }
    event.preventDefault();
    const href = link.getAttribute("href");
    if (href === null) {
      return;
    }
    const anchor = anchorTarget(href);
    if (anchor !== null) {
      document.getElementById(anchor)?.scrollIntoView();
      return;
    }
    if (opening) {
      return;
    }
    opening = true;
    try {
      screen = afterFollow(screen, await gateway.followLink(href));
    } finally {
      opening = false;
    }
  }

  /** A middle click on a link would open a new webview window: not here. */
  function blockAuxiliaryClick(event: MouseEvent) {
    if (linkOf(event)) {
      event.preventDefault();
    }
  }
</script>

<header class="toolbar">
  <button type="button" onclick={open} disabled={opening}>Open</button>
  <RecentFilesMenu {gateway} disabled={opening} onpick={openRecent} />
</header>

<main class="page">
  {#if screen.error}
    <p class="error" role="alert">{screen.error}</p>
  {/if}
  {#if screen.document}
    <!-- The only HTML injected: rendered and sanitized by the backend
         (ammonia), and the CSP forbids inline scripts (ADR 0009). -->
    <!-- Clicks are delegated from the links, which handle the keyboard
         themselves (Enter fires a click). -->
    <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
    <article
      class="preview"
      aria-label="Document preview"
      onclick={followLink}
      onauxclick={blockAuxiliaryClick}
    >
      <!-- eslint-disable-next-line svelte/no-at-html-tags -->
      {@html screen.document.html}
    </article>
  {:else}
    <p class="empty">Open a Markdown file to read it.</p>
  {/if}
</main>

<style>
  .toolbar {
    display: flex;
    gap: 0.5rem;
    padding: 0.5rem 1rem;
    border-bottom: 1px solid var(--color-border);
  }

  .page {
    max-width: var(--reading-width);
    margin: 0 auto;
    padding: 2rem;
  }

  .preview {
    overflow-wrap: anywhere;
  }

  .empty {
    color: var(--color-muted);
  }

  .error {
    margin: 0 0 1.5rem;
    padding: 0.75rem 1rem;
    border: 1px solid var(--color-error);
    border-radius: 6px;
    color: var(--color-error);
    background: var(--color-error-background);
  }
</style>
