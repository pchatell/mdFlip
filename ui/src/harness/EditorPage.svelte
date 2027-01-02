<!-- The editor mounted alone for the @ui steps (`editor-harness.html`,
     never part of the build) until #27 puts it in the window. With a
     document opened by the backend (#10), it also shows the view header's
     file name with its unsaved changes indicator, the error banner, and
     saves on Ctrl+S through the real gateway, with the same rules as the
     window. -->
<script lang="ts">
  import {
    afterEdit,
    afterOpen,
    displayedIsDirty,
    emptyScreen,
    headerFileName,
    saveShortcut,
    type EditorBuffer,
    type OpenedDocument,
    type Screen,
  } from "../core";
  import type { DocumentGateway } from "../gateways";
  import Editor from "../views/Editor.svelte";
  import FileName from "../views/FileName.svelte";
  import { saveDisplayed } from "../views/save";

  let {
    content,
    document,
    gateway,
    onChange,
  }: {
    content: string;
    /** The document open in edit mode, when the backend opened one. */
    document?: OpenedDocument;
    gateway: DocumentGateway;
    onChange: (buffer: EditorBuffer) => void;
  } = $props();

  /** The screen of the document opened, as the window would hold it. */
  function initialScreen(): Screen {
    return document ? afterOpen(emptyScreen, { status: "opened", document }) : emptyScreen;
  }

  let screen: Screen = $state(initialScreen());

  function changed(buffer: EditorBuffer) {
    onChange(buffer);
    if (document) {
      screen = afterEdit(screen, document.id, buffer.text);
    }
  }

  function onkeydown(event: KeyboardEvent) {
    if (document && saveShortcut(event)) {
      event.preventDefault();
      void saveDisplayed(
        gateway,
        () => screen,
        (next) => (screen = next),
      );
    }
  }
</script>

<svelte:window {onkeydown} />

{#if document}
  <header class="view-header">
    <FileName name={headerFileName(screen)} unsaved={displayedIsDirty(screen)} />
  </header>
  {#if screen.error}
    <p class="error" role="alert">{screen.error}</p>
  {/if}
{/if}
<Editor {content} onChange={changed} />

<style>
  .view-header {
    position: relative;
    height: var(--toolbar-height);
  }
</style>
