/**
 * The document screen: the documents open in tabs, the one displayed after
 * opening a file, and the message shown when a file cannot be opened.
 * Payloads follow the `open_document` IPC contract (ADR 0007, ADR 0009,
 * ADR 0014).
 */

/** A document the backend opened. */
export interface OpenedDocument {
  /** Names its tab; a file already open comes back with the id of its tab. */
  id: number;
  path: string;
  fileName: string;
  content: string;
  /**
   * The rendering of `content`, sanitized by the backend: a document opens
   * in preview mode and shows this HTML, not the source text.
   */
  html: string;
}

export type OpenErrorKind = "NotFound" | "CannotRead" | "NotUtf8";

/** Why the chosen file could not be opened. */
export interface OpenError {
  kind: OpenErrorKind;
  fileName: string;
}

/** The outcome of one attempt to open a file. */
export type OpenResult =
  | { status: "opened"; document: OpenedDocument }
  | { status: "cancelled" }
  | { status: "failed"; error: OpenError };

/** What the window shows. */
export interface Screen {
  /** The open documents, one tab each, in the order they were opened. */
  documents: readonly OpenedDocument[];
  /** The id of the document displayed, `null` while none is open. */
  displayed: number | null;
  error: string | null;
  /**
   * The text edited in each tab that differs from the text last opened or
   * saved, by id (#10): the tabs with unsaved changes. None when absent.
   */
  edits?: ReadonlyMap<number, string>;
}

export const emptyScreen: Screen = { documents: [], displayed: null, error: null };

/** The document displayed, if any. */
export function displayedDocument(screen: Screen): OpenedDocument | null {
  return screen.documents.find((document) => document.id === screen.displayed) ?? null;
}

/**
 * The screen after an attempt to open a file. An opened document gets a
 * new tab, or its tab is displayed when it is already open; a cancelled
 * dialog changes nothing; a failure shows a message and keeps the
 * displayed document.
 */
export function afterOpen(screen: Screen, result: OpenResult): Screen {
  switch (result.status) {
    case "opened":
      return { ...withDocument(screen, result.document), error: null };
    case "cancelled":
      return screen;
    case "failed":
      return { ...screen, error: errorMessage(result.error) };
  }
}

/** Displays `document`, in a new tab unless its id already has one. */
function withDocument(screen: Screen, document: OpenedDocument): Screen {
  const open = screen.documents.some((known) => known.id === document.id);
  return {
    ...screen,
    documents: open ? screen.documents : [...screen.documents, document],
    displayed: document.id,
  };
}

/** The sentence shown to the user for a failed open. */
export function errorMessage(error: OpenError): string {
  const file = error.fileName ? `The file "${error.fileName}"` : "The file";
  switch (error.kind) {
    case "NotFound":
      return `${file} does not exist.`;
    case "CannotRead":
      return `${file} cannot be read.`;
    case "NotUtf8":
      return `${file} cannot be read: it is not UTF-8 text.`;
  }
}

/**
 * The sentence shown for a file named by a link or a launch: a missing one
 * "was not found", any other failure reads as a failed open.
 */
export function notFoundMessage(error: OpenError): string {
  if (error.kind === "NotFound" && error.fileName) {
    return `The file "${error.fileName}" was not found.`;
  }
  return errorMessage(error);
}

/** Whether `value` is an open payload of the backend. */
export function isOpenedDocument(value: unknown): value is OpenedDocument {
  if (typeof value !== "object" || value === null) {
    return false;
  }
  const fields = value as Record<string, unknown>;
  return (
    Number.isInteger(fields.id) &&
    ["path", "fileName", "content", "html"].every((key) => typeof fields[key] === "string")
  );
}

const kinds: readonly string[] = ["NotFound", "CannotRead", "NotUtf8"] satisfies OpenErrorKind[];

/**
 * Reads an error rejected by the backend. Anything outside the contract
 * (a Tauri failure, a string) is shown as a file that cannot be read.
 */
export function toOpenError(value: unknown): OpenError {
  if (typeof value === "object" && value !== null) {
    const { kind, fileName } = value as Record<string, unknown>;
    if (typeof kind === "string" && kinds.includes(kind)) {
      return {
        kind: kind as OpenErrorKind,
        fileName: typeof fileName === "string" ? fileName : "",
      };
    }
  }
  return { kind: "CannotRead", fileName: "" };
}
