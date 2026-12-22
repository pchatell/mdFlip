/**
 * Links in the preview: which ones the view handles itself (anchors), and
 * the screen after the backend followed one. Payloads follow the
 * `follow_link` IPC contract (ADR 0010, ADR 0012).
 */
import {
  afterOpen,
  errorMessage,
  type OpenedDocument,
  type OpenError,
  type Screen,
} from "./document";

/**
 * Prefix the backend puts on every heading `id`, against DOM clobbering:
 * a link to `#install` leads to `id="user-content-install"`.
 */
export const HEADING_ID_PREFIX = "user-content-";

/**
 * The `id` of the element an in-document link leads to, or `null` when the
 * link is not an anchor (the backend then follows it).
 */
export function anchorTarget(href: string): string | null {
  const trimmed = href.trim();
  if (!trimmed.startsWith("#")) {
    return null;
  }
  const fragment = trimmed.slice(1);
  let decoded: string;
  try {
    decoded = decodeURIComponent(fragment);
  } catch {
    decoded = fragment;
  }
  return HEADING_ID_PREFIX + decoded;
}

/** The outcome of following a link through the backend. */
export type FollowResult =
  | { status: "external" }
  | { status: "ignored" }
  | { status: "opened"; document: OpenedDocument }
  | { status: "failed"; error: OpenError };

/**
 * Reads the value `follow_link` resolved to. Anything outside the contract
 * is ignored.
 */
export function toFollowResult(value: unknown): FollowResult {
  if (typeof value === "object" && value !== null) {
    const { kind, document } = value as Record<string, unknown>;
    if (kind === "external") {
      return { status: "external" };
    }
    if (kind === "document" && isOpenedDocument(document)) {
      return { status: "opened", document };
    }
  }
  return { status: "ignored" };
}

function isOpenedDocument(value: unknown): value is OpenedDocument {
  if (typeof value !== "object" || value === null) {
    return false;
  }
  const fields = value as Record<string, unknown>;
  return (
    Number.isInteger(fields.id) &&
    ["path", "fileName", "content", "html"].every((key) => typeof fields[key] === "string")
  );
}

/**
 * The screen after following a link. A linked document opens in a new tab,
 * or its tab is displayed when it is already open; a missing one says it was not found; a URL handed to the
 * browser or an ignored link changes nothing.
 */
export function afterFollow(screen: Screen, result: FollowResult): Screen {
  switch (result.status) {
    case "external":
    case "ignored":
      return screen;
    case "opened":
      return afterOpen(screen, result);
    case "failed":
      return { ...screen, error: linkErrorMessage(result.error) };
  }
}

function linkErrorMessage(error: OpenError): string {
  if (error.kind === "NotFound" && error.fileName) {
    return `The file "${error.fileName}" was not found.`;
  }
  return errorMessage(error);
}
