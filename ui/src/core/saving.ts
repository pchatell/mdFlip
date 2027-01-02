/**
 * Unsaved changes and saving (#10, ADR 0018): which tabs have unsaved
 * changes, the text a save writes, the screen after a save, the save
 * shortcut and the message of a failed save. Payloads follow the
 * `save_document` IPC contract.
 */
import type { Screen } from "./document";
import type { TabKey } from "./tabs";

/** Why a tab could not be saved. */
export interface SaveError {
  /** `CannotWrite`, or `NotFound` for a tab the backend does not know. */
  kind: "CannotWrite" | "NotFound";
  fileName: string;
}

/** The outcome of one save. */
export type SaveResult = { status: "saved" } | { status: "failed"; error: SaveError };

/**
 * The screen once the text of the tab `id` was edited to `text`. A text
 * equal to the one last opened or saved leaves no unsaved change (an edit
 * undone). An id that names no open document changes nothing.
 */
export function afterEdit(screen: Screen, id: number, text: string): Screen {
  const document = screen.documents.find((known) => known.id === id);
  if (document === undefined) {
    return screen;
  }
  const edits = new Map(screen.edits);
  if (text === document.content) {
    edits.delete(id);
  } else {
    edits.set(id, text);
  }
  return { ...screen, edits };
}

/** Whether the tab `id` has unsaved changes. */
export function isDirty(screen: Screen, id: number): boolean {
  return screen.edits?.has(id) ?? false;
}

/** Whether the displayed tab has unsaved changes. */
export function displayedIsDirty(screen: Screen): boolean {
  return screen.displayed !== null && isDirty(screen, screen.displayed);
}

/**
 * What the save shortcut writes: the id of the displayed tab and its
 * edited text, or `null` when no tab is displayed or it has no unsaved
 * change.
 */
export function pendingSave(screen: Screen): { id: number; text: string } | null {
  const id = screen.displayed;
  const text = id === null ? undefined : screen.edits?.get(id);
  return id === null || text === undefined ? null : { id, text };
}

/**
 * The screen once `text` was saved, or failed to save, for the tab `id`.
 * Saved, `text` becomes the tab's saved text: the tab has no unsaved change
 * left, unless it was edited again while the save ran. Failed, the tab
 * keeps its changes and the message says the file cannot be saved. A tab
 * closed meanwhile changes nothing.
 */
export function afterSave(screen: Screen, id: number, text: string, result: SaveResult): Screen {
  if (!screen.documents.some((document) => document.id === id)) {
    return screen;
  }
  if (result.status === "failed") {
    return { ...screen, error: saveErrorMessage(result.error) };
  }
  const documents = screen.documents.map((document) =>
    document.id === id ? { ...document, content: text } : document,
  );
  const edits = new Map(screen.edits);
  if (edits.get(id) === text) {
    edits.delete(id);
  }
  return { ...screen, documents, edits, error: null };
}

/** The sentence shown for a failed save. */
export function saveErrorMessage(error: SaveError): string {
  const file = error.fileName ? `The file "${error.fileName}"` : "The file";
  return `${file} cannot be saved.`;
}

/**
 * Reads an error rejected by `save_document`. Anything outside the contract
 * (a Tauri failure, a string) is shown as a file that cannot be written.
 */
export function toSaveError(value: unknown): SaveError {
  if (typeof value === "object" && value !== null) {
    const { kind, fileName } = value as Record<string, unknown>;
    if (kind === "CannotWrite" || kind === "NotFound") {
      return { kind, fileName: typeof fileName === "string" ? fileName : "" };
    }
  }
  return { kind: "CannotWrite", fileName: "" };
}

/** Whether a keyboard event is Ctrl+S, which saves the displayed tab. */
export function saveShortcut(event: TabKey): boolean {
  return (
    event.key.toLowerCase() === "s" &&
    event.ctrlKey &&
    !event.shiftKey &&
    !event.altKey &&
    !event.metaKey
  );
}

/**
 * The accessible name of a tab or file name labelled `label`: it adds
 * "unsaved changes" when there are some (docs/style-guide.md, "Tabs").
 */
export function unsavedLabel(label: string, dirty: boolean): string {
  return dirty ? `${label}, unsaved changes` : label;
}
