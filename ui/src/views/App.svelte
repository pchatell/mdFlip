<!-- Root view (docs/style-guide.md, "Interface"): the view header with the
     file name, or the tabs from two open documents on (#91), and the More
     options menu, then the document area, which scrolls under it and holds
     the reading column: an error banner and the preview of the displayed
     document with its links, or "No file is open" when none is. Each tab
     keeps its reading position; Ctrl+Tab and Ctrl+Shift+Tab move between
     tabs, Ctrl+W closes the displayed one (#92). A file the system opens
     (command line, double-click, "Open with") gets a tab too (#12). It
     applies the theme the reader chose (#34) to the root element.
     Mermaid blocks of the preview are drawn as diagrams (#24).
     Ctrl+S saves the displayed tab when it has unsaved changes, which the
     file name or the tab flags (#10); a failed save shows its message in
     the banner.
     The editor and the mode toggle arrive with their stories (#27): edit
     mode then reports each change with `afterEdit`. -->
<script lang="ts">
  import {
    adjacentTab,
    afterClose,
    afterFollow,
    afterLaunch,
    afterOpen,
    afterRecentOpen,
    afterShow,
    anchorTarget,
    closeShortcut,
    DEFAULT_THEME,
    displayedDocument,
    displayedIsDirty,
    emptyScreen,
    forgetPosition,
    headerFileName,
    positionOf,
    rememberPosition,
    saveShortcut,
    shortcutStep,
    showsTabs,
    themeAttribute,
    type ReadingPositions,
    type Screen,
    type ThemeChoice,
  } from "../core";
  import { onMount, tick } from "svelte";
  import type { DocumentGateway } from "../gateways";
  import { drawDiagrams } from "./diagrams";
  import FileName from "./FileName.svelte";
  import { saveDisplayed } from "./save";
  import MoreOptionsMenu from "./MoreOptionsMenu.svelte";
  import Tabs from "./Tabs.svelte";

  let { gateway }: { gateway: DocumentGateway } = $props();

  let screen: Screen = $state(emptyScreen);
  const shown = $derived(displayedDocument(screen));
  let opening = $state(false);
  /** Set while a save runs, so that Ctrl+S held down writes once. */
  let saving = false;
  /** The tabs with unsaved changes. */
  const unsaved = $derived(new Set(screen.edits?.keys()));
  /** The scrolling document area, whose offset each tab keeps. */
  let area: HTMLElement | undefined = $state();
  /** The preview of the displayed document, whose Mermaid blocks are drawn. */
  let article: HTMLElement | undefined = $state();
  /** Where each tab was left, saved when another tab is displayed. */
  let positions: ReadingPositions = new Map();
  /** Whether the document is scrolled: the header then shows its bottom border. */
  let scrolled = $state(false);
  /** Set once the reader chooses, so a late saved value does not override it. */
  let chosen = false;
  let theme: ThemeChoice = $state(DEFAULT_THEME);

  // The saved choice, read once at startup. Until it arrives the system
  // theme applies, which is also the default.
  onMount(() => {
    void gateway.getTheme().then((saved) => {
      if (!chosen) {
        theme = saved;
      }
    });
  });

  // Files the system opens, the one MdFlip was started with first (#12).
  onMount(() => {
    void gateway.watchLaunches((result) => {
      void display(afterLaunch(screen, result));
    });
  });

  // System removes the attribute: theme.css then follows the system (#33).
  $effect(() => {
    const attribute = themeAttribute(theme);
    if (attribute === null) {
      delete document.documentElement.dataset.theme;
    } else {
      document.documentElement.dataset.theme = attribute;
    }
  });

  // Each time the preview shows other HTML, once it is in the page.
  $effect(() => {
    if (shown?.html !== undefined && article) {
      void drawDiagrams(article);
    }
  });

  /** Applies a choice at once and keeps it; a failed save only costs the restart. */
  async function chooseTheme(choice: ThemeChoice) {
    chosen = true;
    theme = choice;
    try {
      await gateway.setTheme(choice);
    } catch (error) {
      console.error("MdFlip: cannot save the theme", error);
    }
  }

  /**
   * Shows `next`. When it displays another tab, the reading position of the
   * tab left is saved and the one of the tab shown is restored.
   */
  async function display(next: Screen) {
    const left = screen.displayed;
    if (left !== null && next.displayed !== left && area) {
      positions = rememberPosition(positions, left, area.scrollTop);
    }
    screen = next;
    if (next.displayed !== left && next.displayed !== null) {
      await tick();
      if (area) {
        area.scrollTop = positionOf(positions, next.displayed);
        scrolled = area.scrollTop > 0;
      }
    }
  }

  /** Displays the tab `id`, then tells the backend, which sets the window title. */
  async function showTab(id: number) {
    if (id === screen.displayed) {
      return;
    }
    await display(afterShow(screen, id));
    await gateway.showDocument(id);
  }

  /**
   * Closes the tab `id`, then tells the backend, which forgets it and sets
   * the window title. The tab displayed next comes back where it was left.
   */
  async function closeTab(id: number) {
    const next = afterClose(screen, id);
    if (next === screen) {
      return;
    }
    await display(next);
    positions = forgetPosition(positions, id);
    await gateway.closeDocument(id);
  }

  async function open() {
    opening = true;
    try {
      // The screen is read once the dialog closes: a tab may have been
      // displayed meanwhile.
      const result = await gateway.openDocument();
      await display(afterOpen(screen, result));
    } finally {
      opening = false;
    }
  }

  async function openRecent(path: string) {
    opening = true;
    try {
      const result = await gateway.openRecentFile(path);
      await display(afterRecentOpen(screen, result));
    } finally {
      opening = false;
    }
  }

  /** Saves the displayed tab, unless a save is already running. */
  async function save() {
    if (saving) {
      return;
    }
    saving = true;
    try {
      await saveDisplayed(
        gateway,
        () => screen,
        (next) => (screen = next),
      );
    } finally {
      saving = false;
    }
  }

  /**
   * Ctrl+Tab and Ctrl+Shift+Tab move between tabs, wherever the focus is.
   * Ctrl+W closes the displayed document, and does nothing when none is
   * open. Ctrl+S saves the displayed one; the webview never saves the page.
   */
  function onkeydown(event: KeyboardEvent) {
    if (saveShortcut(event)) {
      event.preventDefault();
      void save();
      return;
    }
    if (closeShortcut(event)) {
      event.preventDefault();
      if (screen.displayed !== null) {
        void closeTab(screen.displayed);
      }
      return;
    }
    const step = shortcutStep(event);
    if (step === null || !showsTabs(screen)) {
      return;
    }
    event.preventDefault();
    const next = adjacentTab(screen, step);
    if (next !== null) {
      void showTab(next);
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
    const source = screen.displayed;
    if (opening || source === null) {
      return;
    }
    opening = true;
    try {
      const result = await gateway.followLink(source, href);
      await display(afterFollow(screen, result));
    } finally {
      opening = false;
    }
  }

  function onscroll(event: Event) {
    scrolled = event.currentTarget instanceof Element && event.currentTarget.scrollTop > 0;
  }

  /** A middle click on a link would open a new webview window: not here. */
  function blockAuxiliaryClick(event: MouseEvent) {
    if (linkOf(event)) {
      event.preventDefault();
    }
  }
</script>

<svelte:window {onkeydown} />

<header class="view-header" class:scrolled>
  {#if showsTabs(screen)}
    <Tabs
      documents={screen.documents}
      displayed={screen.displayed}
      {unsaved}
      onshow={showTab}
      onclose={closeTab}
    />
  {:else}
    <FileName name={headerFileName(screen)} unsaved={displayedIsDirty(screen)} />
  {/if}
  <div class="actions">
    <MoreOptionsMenu
      {gateway}
      disabled={opening}
      {theme}
      onopen={open}
      onpick={openRecent}
      onchoosetheme={chooseTheme}
    />
  </div>
</header>

<main class="document" {onscroll} bind:this={area}>
  <div class="column">
    {#if screen.error}
      <p class="error" role="alert">{screen.error}</p>
    {/if}
    {#if shown}
      <!-- The only HTML injected: rendered and sanitized by the backend
           (ammonia), and the CSP forbids inline scripts (ADR 0009).
           Its typography is in preview.css. -->
      <!-- Clicks are delegated from the links, which handle the keyboard
           themselves (Enter fires a click). -->
      <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
      <article
        class="preview"
        aria-label="Document preview"
        bind:this={article}
        onclick={followLink}
        onauxclick={blockAuxiliaryClick}
      >
        <!-- eslint-disable-next-line svelte/no-at-html-tags -->
        {@html shown.html}
      </article>
    {:else}
      <!-- The title of the empty state (docs/style-guide.md, "Empty
           state"); its open and recent-file links arrive with their story. -->
      <p class="empty">No file is open</p>
    {/if}
  </div>
</main>

<style>
  /* The header stays; only the document area scrolls (guide, "Layout"). */
  :global(#app) {
    display: flex;
    flex-direction: column;
    height: 100%;
  }

  .view-header {
    position: relative;
    display: flex;
    flex: none;
    align-items: center;
    justify-content: flex-end;
    height: var(--toolbar-height);
    padding: 0 0.5rem;
    border-bottom: 1px solid transparent;
    background: var(--color-background);
  }

  .view-header.scrolled {
    border-bottom-color: var(--color-border);
  }

  .actions {
    display: flex;
    gap: 0.25rem;
  }

  .document {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
  }

  .column {
    max-width: var(--reading-width);
    margin-inline: auto;
    padding: 3rem 2.5rem 6rem;
  }

  @media (width < 640px) {
    .column {
      padding: 2rem 1.25rem 4rem;
    }
  }

  .empty {
    margin: 0;
    font-size: 1.125rem;
    font-weight: 600;
    text-align: center;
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
