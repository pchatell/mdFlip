<!-- The More options button of the view header and its menu
     (docs/style-guide.md, "More options menu"): "Open…", "Recent files",
     whose files are read from the backend each time the group opens, and
     "Theme" (System, Light, Dark, the current one checked).
     Keyboard: arrows, Home and End move, Enter chooses, Right opens the
     recent files or the themes and Left closes them, Escape and Tab close
     the menu and give the focus back to the button. -->
<script lang="ts">
  import { tick } from "svelte";
  import {
    menuFocusAfter,
    THEME_CHOICES,
    themeLabel,
    type RecentFile,
    type ThemeChoice,
  } from "../core";
  import type { DocumentGateway } from "../gateways";
  import Icon from "./icons/Icon.svelte";

  let {
    gateway,
    disabled,
    theme,
    onopen,
    onpick,
    onchoosetheme,
  }: {
    gateway: DocumentGateway;
    disabled: boolean;
    theme: ThemeChoice;
    onopen: () => void;
    onpick: (path: string) => void;
    onchoosetheme: (choice: ThemeChoice) => void;
  } = $props();

  let expanded = $state(false);
  let recentExpanded = $state(false);
  let themeExpanded = $state(false);
  let files: RecentFile[] = $state([]);
  let unavailable = $state(false);

  let root: HTMLDivElement | undefined = $state();
  let button: HTMLButtonElement | undefined = $state();
  let menu: HTMLDivElement | undefined = $state();
  let recentItem: HTMLButtonElement | undefined = $state();
  let themeItem: HTMLButtonElement | undefined = $state();

  function items(): HTMLElement[] {
    return menu
      ? [...menu.querySelectorAll<HTMLElement>('[role="menuitem"], [role="menuitemradio"]')]
      : [];
  }

  async function focusItem(index: number) {
    await tick();
    items()[index]?.focus();
  }

  async function show() {
    expanded = true;
    recentExpanded = false;
    themeExpanded = false;
    await focusItem(0);
  }

  function close(returnFocus: boolean) {
    expanded = false;
    recentExpanded = false;
    themeExpanded = false;
    if (returnFocus) {
      button?.focus();
    }
  }

  function toggle() {
    if (expanded) {
      close(false);
    } else {
      void show();
    }
  }

  async function showRecent() {
    try {
      files = await gateway.listRecentFiles();
      unavailable = false;
    } catch (error) {
      // The group still opens, empty, and says the list could not be read.
      console.error("MdFlip: cannot list the recent files", error);
      files = [];
      unavailable = true;
    }
    recentExpanded = true;
  }

  async function toggleRecent() {
    if (recentExpanded) {
      recentExpanded = false;
      return;
    }
    await showRecent();
  }

  function toggleTheme() {
    themeExpanded = !themeExpanded;
  }

  function chooseTheme(choice: ThemeChoice) {
    close(true);
    onchoosetheme(choice);
  }

  function chooseOpen() {
    close(true);
    onopen();
  }

  function pick(path: string) {
    close(true);
    onpick(path);
  }

  async function onkeydown(event: KeyboardEvent) {
    const all = items();
    const current = all.indexOf(document.activeElement as HTMLElement);
    const group = all[current]?.dataset.group;
    if (event.key === "Escape" || event.key === "Tab") {
      // The focused item is about to leave the DOM: give the focus back to
      // the button instead of letting Tab move on from a removed element.
      event.preventDefault();
      close(true);
      return;
    }
    if (event.key === "ArrowRight" && document.activeElement === recentItem) {
      event.preventDefault();
      if (!recentExpanded) {
        await showRecent();
      }
      await focusItem(current + 1);
      return;
    }
    if (event.key === "ArrowRight" && document.activeElement === themeItem) {
      event.preventDefault();
      themeExpanded = true;
      await focusItem(current + 1);
      return;
    }
    if (event.key === "ArrowLeft" && group === "recent") {
      event.preventDefault();
      recentExpanded = false;
      recentItem?.focus();
      return;
    }
    if (event.key === "ArrowLeft" && group === "theme") {
      event.preventDefault();
      themeExpanded = false;
      themeItem?.focus();
      return;
    }
    const next = menuFocusAfter(event.key, current, all.length);
    if (next !== null) {
      event.preventDefault();
      all[next]?.focus();
    }
  }

  /** A press anywhere else closes the menu. */
  function onwindowpointerdown(event: PointerEvent) {
    if (expanded && root && event.target instanceof Node && !root.contains(event.target)) {
      close(false);
    }
  }
</script>

<svelte:window onpointerdown={onwindowpointerdown} />

<div class="more-options" bind:this={root}>
  <button
    bind:this={button}
    type="button"
    class="icon-button"
    aria-label="More options"
    title="More options"
    aria-haspopup="menu"
    aria-expanded={expanded}
    onclick={toggle}
    {disabled}
  >
    <Icon name="ellipsis" />
  </button>
  {#if expanded}
    <div
      bind:this={menu}
      class="menu"
      role="menu"
      aria-label="More options"
      tabindex="-1"
      {onkeydown}
    >
      <button type="button" role="menuitem" tabindex="-1" class="item" onclick={chooseOpen}>
        Open…
      </button>
      <button
        bind:this={recentItem}
        type="button"
        role="menuitem"
        tabindex="-1"
        class="item"
        aria-expanded={recentExpanded}
        onclick={toggleRecent}
      >
        <span>Recent files</span>
        <span class="chevron">
          <Icon name={recentExpanded ? "chevron-down" : "chevron-right"} />
        </span>
      </button>
      {#if recentExpanded}
        <div class="recent" role="group" aria-label="Recent files">
          {#if unavailable}
            <p class="note">Recent files unavailable.</p>
          {:else if files.length === 0}
            <p class="note">No recent files.</p>
          {:else}
            {#each files as file (file.path)}
              <button
                type="button"
                role="menuitem"
                tabindex="-1"
                class="item"
                data-group="recent"
                title={file.path}
                onclick={() => pick(file.path)}
              >
                <span class="name">{file.fileName}</span>
              </button>
            {/each}
          {/if}
        </div>
      {/if}
      <div class="separator" role="separator"></div>
      <button
        bind:this={themeItem}
        type="button"
        role="menuitem"
        tabindex="-1"
        class="item"
        aria-expanded={themeExpanded}
        onclick={toggleTheme}
      >
        <span>Theme</span>
        <span class="hint">
          {themeLabel(theme)}
          <span class="chevron">
            <Icon name={themeExpanded ? "chevron-down" : "chevron-right"} />
          </span>
        </span>
      </button>
      {#if themeExpanded}
        <div class="recent" role="group" aria-label="Theme">
          {#each THEME_CHOICES as choice (choice)}
            <button
              type="button"
              role="menuitemradio"
              tabindex="-1"
              class="item choice"
              data-group="theme"
              aria-checked={choice === theme}
              onclick={() => chooseTheme(choice)}
            >
              <span class="check">
                {#if choice === theme}<Icon name="check" />{/if}
              </span>
              <span class="name">{themeLabel(choice)}</span>
            </button>
          {/each}
        </div>
      {/if}
    </div>
  {/if}
</div>

<style>
  .more-options {
    position: relative;
  }

  .icon-button {
    display: grid;
    place-items: center;
    width: 1.75rem;
    height: 1.75rem;
    padding: 0;
    border: 0;
    border-radius: 4px;
    color: var(--color-muted);
    background: none;
    cursor: pointer;
    transition: var(--transition-colour);
  }

  .icon-button:hover,
  .icon-button[aria-expanded="true"] {
    color: var(--color-text);
    background: var(--color-surface);
  }

  .icon-button:disabled {
    cursor: default;
    opacity: 0.5;
  }

  .menu {
    position: absolute;
    top: calc(100% + 4px);
    right: 0;
    z-index: 1;
    min-width: 14rem;
    max-width: min(24rem, calc(100vw - 1rem));
    padding: 0.25rem;
    border: 1px solid var(--color-border);
    border-radius: 8px;
    background: var(--color-background);
    box-shadow: 0 4px 16px rgb(0 0 0 / 0.12);
  }

  .menu:focus {
    outline: none;
  }

  .item {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.5rem;
    width: 100%;
    height: 1.875rem;
    padding: 0 0.625rem;
    border: 0;
    border-radius: 4px;
    font: inherit;
    font-size: 0.8125rem;
    line-height: 1;
    text-align: left;
    color: var(--color-text);
    background: none;
    cursor: pointer;
    transition: var(--transition-colour);
  }

  .item:hover,
  .item:focus-visible,
  .item:focus {
    outline: none;
    background: var(--color-surface);
  }

  .chevron {
    display: grid;
    color: var(--color-faint);
  }

  .recent {
    padding-left: 0.75rem;
  }

  .separator {
    height: 1px;
    margin: 0.25rem 0;
    background: var(--color-border);
  }

  .hint {
    display: flex;
    align-items: center;
    gap: 0.25rem;
    color: var(--color-faint);
  }

  .item.choice {
    justify-content: flex-start;
  }

  .check {
    display: grid;
    width: 1rem;
    color: var(--color-accent);
  }

  .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .note {
    margin: 0;
    padding: 0.375rem 0.625rem;
    font-size: 0.8125rem;
    color: var(--color-muted);
  }
</style>
