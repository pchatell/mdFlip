/**
 * Mounts the editor alone, for the @ui steps of #28 and #10
 * (`editor-harness.html`, never part of the build). A step sets
 * `window.editorHarness.content` before the page loads, and the document
 * the backend opened when the page saves it (#10); the page records each
 * change of the text with the time it was laid out, so a step can measure
 * the typing latency.
 */
import { mount } from "svelte";
import type { EditorBuffer, OpenedDocument } from "../core";
import { TauriDocumentGateway } from "../gateways";
import EditorPage from "./EditorPage.svelte";
import "../views/theme.css";

/** What a step and this page share. */
export interface EditorHarness {
  /** The text the editor opens with. */
  content: string;
  /** The document of the backend the text belongs to, if any (#10). */
  document?: OpenedDocument;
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

const harness: EditorHarness = {
  content: window.editorHarness?.content ?? "",
  document: window.editorHarness?.document,
  changes: [],
};
window.editorHarness = harness;

mount(EditorPage, {
  target,
  props: {
    content: harness.content,
    document: harness.document,
    gateway: new TauriDocumentGateway(),
    onChange: (buffer: EditorBuffer) => {
      // Reading a size forces the layout of the change before the time is taken.
      void target.offsetHeight;
      harness.changes.push({ buffer, at: performance.now() });
    },
  },
});
