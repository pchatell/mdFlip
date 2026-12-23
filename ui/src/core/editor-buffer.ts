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
 * A buffer whose text is built only when read, at most once. A keystroke
 * then costs no copy of the whole document: the editor knows its line count
 * already, and the text is needed only by whoever reads it (a save, a test).
 */
export function lazyEditorBuffer(lineCount: number, read: () => string): EditorBuffer {
  let text: string | undefined;
  return {
    lineCount,
    get text() {
      text ??= read();
      return text;
    },
  };
}
