<!-- The source editor of edit mode (#28, ADR 0015): Markdown highlighting,
     undo and redo, line numbers. CodeMirror is imported on demand, the first
     time an editor is shown, so it stays out of the JS loaded at startup.
     The mode switch that shows it comes with #27. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { lazyEditorBuffer, type EditorBuffer } from "../core";

  let {
    content,
    onChange,
  }: {
    /** The text the editor opens with. */
    content: string;
    /** Called after each change of the text. */
    onChange?: (buffer: EditorBuffer) => void;
  } = $props();

  let host: HTMLElement;

  onMount(() => {
    let destroyed = false;
    let destroy: (() => void) | undefined;
    void import("./codemirror").then(({ createEditor }) => {
      if (destroyed) {
        return;
      }
      const view = createEditor(host, content, (doc) =>
        onChange?.(lazyEditorBuffer(doc.lines, () => doc.toString())),
      );
      destroy = () => view.destroy();
    });
    return () => {
      destroyed = true;
      destroy?.();
    };
  });
</script>

<div class="editor" bind:this={host}></div>
