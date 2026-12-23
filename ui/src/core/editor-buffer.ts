/**
 * The source text in edit mode (#28): the plain model behind the editor
 * view, free of CodeMirror, so that its rules are testable without a
 * browser.
 */

/** The text being edited and the number of lines the editor shows. */
export interface EditorBuffer {
  readonly text: string;
  readonly lineCount: number;
}

/**
 * The number of lines of `text`, counted as the editor counts them: an
 * empty text is one line, and a trailing line break starts a last, empty
 * line. `\r\n`, `\r` and `\n` each end a line.
 */
export function lineCount(text: string): number {
  return text.split(/\r\n|\r|\n/).length;
}

/** The buffer for a text. */
export function toEditorBuffer(text: string): EditorBuffer {
  return { text, lineCount: lineCount(text) };
}
