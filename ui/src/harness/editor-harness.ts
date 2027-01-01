/**
 * Mounts the editor alone, for the @ui steps of #28 (`editor-harness.html`,
 * never part of the build). A step sets `window.editorHarness.content`
 * before the page loads; the page records each change of the text with the
 * time it was laid out, so a step can measure the typing latency.
 */
import { mount } from "svelte";
import type { EditorBuffer } from "../core";
import Editor from "../views/Editor.svelte";
import "../views/theme.css";

/** What a step and this page share. */
export interface EditorHarness {
  /** The text the editor opens with. */
  content: string;
  /** Each change, in order, with `performance.now()` once laid out. */
  changes: { buffer: EditorBuffer; at: number }[];
}

declare global {
  interface Window {
    editorHarness?: Partial<EditorHarness>;
  }
}

const target = document.getElementById("editor");
if (!target) {
  throw new Error("#editor element missing from editor-harness.html");
}

const harness: EditorHarness = { content: window.editorHarness?.content ?? "", changes: [] };
window.editorHarness = harness;

mount(Editor, {
  target,
  props: {
    content: harness.content,
    onChange: (buffer: EditorBuffer) => {
      // Reading a size forces the layout of the change before the time is taken.
      void target.offsetHeight;
      harness.changes.push({ buffer, at: performance.now() });
    },
  },
});
