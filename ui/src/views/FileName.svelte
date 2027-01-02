<!-- The file name of the view header (docs/style-guide.md, "Interface"),
     centred, with a `•` after it while the document has unsaved changes
     (#10). -->
<script lang="ts">
  let { name, unsaved = false }: { name: string; unsaved?: boolean } = $props();
</script>

<span class="file-name">
  {name}{#if unsaved}<span class="unsaved" role="img" aria-label="unsaved changes"> •</span>{/if}
</span>

<style>
  .file-name {
    position: absolute;
    left: 50%;
    max-width: calc(100% - 8rem);
    overflow: hidden;
    transform: translateX(-50%);
    font-size: 0.8125rem;
    font-weight: 500;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--color-muted);
  }
</style>
