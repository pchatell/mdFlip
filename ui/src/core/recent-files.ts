/**
 * The recent files: how an entry is shown, and the screen after reopening
 * one. Payloads follow the `list_recent_files` and `open_recent_file` IPC
 * contract (ADR 0008).
 */
import { afterOpen, errorMessage, type OpenResult, type Screen } from "./document";

/** A recently opened file, as listed in the menu. */
export interface RecentFile {
  path: string;
  fileName: string;
}

/** The last component of a Windows or Unix path. */
export function fileNameOf(path: string): string {
  const parts = path.split(/[\\/]/).filter((part) => part !== "");
  return parts.at(-1) ?? path;
}

/**
 * Reads the paths sent by `list_recent_files`, newest first. Anything
 * outside the contract gives an empty list.
 */
export function toRecentFiles(value: unknown): RecentFile[] {
  if (!Array.isArray(value)) {
    return [];
  }
  return value
    .filter((path): path is string => typeof path === "string" && path !== "")
    .map((path) => ({ path, fileName: fileNameOf(path) }));
}

/**
 * The screen after reopening a recent file. A missing file says so and
 * that it left the list; any other outcome reads as a regular open.
 */
export function afterRecentOpen(screen: Screen, result: OpenResult): Screen {
  if (result.status === "failed" && result.error.kind === "NotFound") {
    return { document: screen.document, error: notFoundMessage(result.error.fileName) };
  }
  return afterOpen(screen, result);
}

function notFoundMessage(fileName: string): string {
  if (!fileName) {
    return `${errorMessage({ kind: "NotFound", fileName })} It was removed from the recent files.`;
  }
  return `The file "${fileName}" was not found. It was removed from the recent files.`;
}
