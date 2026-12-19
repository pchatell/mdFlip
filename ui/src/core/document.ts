/**
 * The document screen: what is displayed after opening a file, and the
 * message shown when a file cannot be opened. Payloads follow the
 * `open_document` IPC contract (ADR 0007, ADR 0009).
 */

/** A document the backend opened. */
export interface OpenedDocument {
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
  document: OpenedDocument | null;
  error: string | null;
}

export const emptyScreen: Screen = { document: null, error: null };

/**
 * The screen after an attempt to open a file. A cancelled dialog changes
 * nothing; a failure shows a message and keeps the displayed document.
 */
export function afterOpen(screen: Screen, result: OpenResult): Screen {
  switch (result.status) {
    case "opened":
      return { document: result.document, error: null };
    case "cancelled":
      return screen;
    case "failed":
      return { document: screen.document, error: errorMessage(result.error) };
  }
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
