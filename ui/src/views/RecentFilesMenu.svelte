<!-- "Recent files" toolbar button: lists the recently opened files, newest
     first, read from the backend each time the menu opens. -->
<script lang="ts">
  import type { RecentFile } from "../core";
  import type { DocumentGateway } from "../gateways";

  let {
    gateway,
    disabled,
    onpick,
  }: { gateway: DocumentGateway; disabled: boolean; onpick: (path: string) => void } = $props();

  let open = $state(false);
  let files: RecentFile[] = $state([]);
  let unavailable = $state(false);

  async function toggle() {
    if (open) {
      open = false;
      return;
    }
    try {
      files = await gateway.listRecentFiles();
      unavailable = false;
    } catch (error) {
      // The menu still opens, empty, and says the list could not be read.
      console.error("MdFlip: cannot list the recent files", error);
      files = [];
      unavailable = true;
    }
    open = true;
  }

  function pick(path: string) {
    open = false;
    onpick(path);
  }

  function onkeydown(event: KeyboardEvent) {
    if (event.key === "Escape") {
      open = false;
    }
  }
</script>

<div class="recent">
  <button type="button" aria-expanded={open} onclick={toggle} {disabled} {onkeydown}>
    Recent files
  </button>
  {#if open}
    <div class="menu">
      {#if unavailable}
        <p class="empty">Recent files unavailable.</p>
      {:else if files.length === 0}
        <p class="empty">No recent files.</p>
      {:else}
        <ul aria-label="Recent files">
          {#each files as file (file.path)}
            <li>
              <button type="button" title={file.path} onclick={() => pick(file.path)} {onkeydown}>
                {file.fileName}
              </button>
            </li>
          {/each}
        </ul>
      {/if}
    </div>
  {/if}
</div>

<style>
  .recent {
    position: relative;
  }

  .menu {
    position: absolute;
    top: calc(100% + 0.25rem);
    left: 0;
    z-index: 1;
    min-width: 14rem;
    max-width: 24rem;
    padding: 0.25rem 0;
    border: 1px solid var(--color-border);
    border-radius: 6px;
    background: var(--color-background);
    box-shadow: 0 4px 12px rgb(0 0 0 / 12%);
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li button {
    display: block;
    width: 100%;
    padding: 0.375rem 0.75rem;
    overflow: hidden;
    border: 0;
    font: inherit;
    text-align: left;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: inherit;
    background: none;
    cursor: pointer;
  }

  li button:hover,
  li button:focus-visible {
    background: var(--color-hover);
  }

  .empty {
    margin: 0;
    padding: 0.375rem 0.75rem;
    color: var(--color-muted);
  }
</style>
