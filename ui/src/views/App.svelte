<!-- Root view: the Open and Recent files buttons, the preview of the document
     and an error banner.
     The editor and the mode toggle arrive with their stories. -->
<script lang="ts">
  import { afterOpen, afterRecentOpen, emptyScreen, type Screen } from "../core";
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
    <!-- eslint-disable-next-line svelte/no-at-html-tags -->
    <article class="preview" aria-label="Document preview">{@html screen.document.html}</article>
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
