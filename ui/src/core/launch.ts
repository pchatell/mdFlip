/**
 * Launches of MdFlip: a Markdown file opened from the command line, a
 * double-click or "Open with" (#12). Payloads follow the `watch_launches`
 * IPC contract (ADR 0014).
 */
import {
  afterOpen,
  isOpenedDocument,
  notFoundMessage,
  toOpenError,
  type OpenResult,
  type Screen,
} from "./document";

/**
 * Reads a value sent by `watch_launches`: `{ status: "opened", document }`
 * or `{ status: "failed", error }`. Anything outside the contract is read
 * as a file that cannot be read.
 */
export function toLaunchResult(value: unknown): OpenResult {
  if (typeof value === "object" && value !== null) {
    const { status, document, error } = value as Record<string, unknown>;
    if (status === "opened" && isOpenedDocument(document)) {
      return { status: "opened", document };
    }
    if (status === "failed") {
      return { status: "failed", error: toOpenError(error) };
    }
  }
  return { status: "failed", error: toOpenError(undefined) };
}

/**
 * The screen after a launch. Its document opens in a new tab, or its tab is
 * displayed when it is already open. A missing file says it was not found,
 * in the window: over the empty state when nothing is open, above the
 * displayed document otherwise, which stays.
 */
export function afterLaunch(screen: Screen, result: OpenResult): Screen {
  if (result.status === "failed") {
    return { ...screen, error: notFoundMessage(result.error) };
  }
  return afterOpen(screen, result);
}
