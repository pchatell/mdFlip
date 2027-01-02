/**
 * The tabs of the open documents (docs/style-guide.md, "Tabs"; ADR 0014):
 * when the tab bar shows, which tab the keyboard moves to, which one a
 * close displays, the label of each tab, and the reading position each tab
 * keeps.
 */
import type { OpenedDocument, Screen } from "./document";
import { fileNameOf } from "./recent-files";

/** The tab bar shows from two open documents on; one keeps the file name. */
export function showsTabs(screen: Screen): boolean {
  return screen.documents.length > 1;
}

/**
 * The screen once the tab `id` is displayed. An id that names no open
 * document changes nothing. A message about an earlier open goes away.
 */
export function afterShow(screen: Screen, id: number): Screen {
  if (!screen.documents.some((document) => document.id === id)) {
    return screen;
  }
  return { ...screen, displayed: id, error: null };
}

/**
 * The screen once the tab `id` is closed (#92). Closing the displayed tab
 * displays its right-hand neighbour, or the left-hand one when it was the
 * last of the row, or nothing once no document is left; closing another
 * tab keeps the displayed one. The backend applies the same rule for the
 * window title. An id that names no open document changes nothing. A
 * message about an earlier open goes away. The unsaved changes of the tab
 * closed are dropped; the other tabs keep theirs.
 */
export function afterClose(screen: Screen, id: number): Screen {
  const index = screen.documents.findIndex((document) => document.id === id);
  if (index < 0) {
    return screen;
  }
  const documents = screen.documents.filter((document) => document.id !== id);
  const displayed =
    screen.displayed === id
      ? ((documents[index] ?? documents.at(-1))?.id ?? null)
      : screen.displayed;
  if (screen.edits === undefined) {
    return { documents, displayed, error: null };
  }
  const edits = new Map(screen.edits);
  edits.delete(id);
  return { documents, displayed, error: null, edits };
}

/**
 * The id of the tab `step` places after the displayed one (`1` next, `-1`
 * previous), wrapping around at both ends; `null` while nothing is open.
 */
export function adjacentTab(screen: Screen, step: 1 | -1): number | null {
  const count = screen.documents.length;
  if (count === 0) {
    return null;
  }
  const current = screen.documents.findIndex((document) => document.id === screen.displayed);
  const from = current < 0 ? 0 : current;
  return screen.documents[(from + step + count) % count]?.id ?? null;
}

/** The keys of a keyboard event that move between tabs. */
export interface TabKey {
  key: string;
  ctrlKey: boolean;
  shiftKey: boolean;
  altKey: boolean;
  metaKey: boolean;
}

/**
 * The step a shortcut of the window moves by: Ctrl+Tab next, Ctrl+Shift+Tab
 * previous; `null` for any other key.
 */
export function shortcutStep(event: TabKey): 1 | -1 | null {
  if (event.key !== "Tab" || !event.ctrlKey || event.altKey || event.metaKey) {
    return null;
  }
  return event.shiftKey ? -1 : 1;
}

/** Whether a keyboard event is Ctrl+W, which closes the displayed tab. */
export function closeShortcut(event: TabKey): boolean {
  return (
    event.key.toLowerCase() === "w" &&
    event.ctrlKey &&
    !event.shiftKey &&
    !event.altKey &&
    !event.metaKey
  );
}

/**
 * The step a key moves by when a tab has the focus: Right next, Left
 * previous; `null` for any other key.
 */
export function focusedTabStep(key: string): 1 | -1 | null {
  switch (key) {
    case "ArrowRight":
      return 1;
    case "ArrowLeft":
      return -1;
    default:
      return null;
  }
}

/** The name of the folder holding `path`, or `""` at the root. */
function folderOf(path: string): string {
  const parts = path.split(/[\\/]/).filter((part) => part !== "");
  return parts.length > 1 ? (parts.at(-2) ?? "") : "";
}

/**
 * The label of each tab, by id: its file name, with its folder when another
 * open document has the same name (`notes.md (work)`).
 */
export function tabLabels(documents: readonly OpenedDocument[]): Map<number, string> {
  const nameOf = (document: OpenedDocument) => document.fileName || fileNameOf(document.path);
  const counts = new Map<string, number>();
  for (const document of documents) {
    counts.set(nameOf(document), (counts.get(nameOf(document)) ?? 0) + 1);
  }
  return new Map(
    documents.map((document) => {
      const name = nameOf(document);
      const folder = folderOf(document.path);
      const shared = (counts.get(name) ?? 0) > 1 && folder !== "";
      return [document.id, shared ? `${name} (${folder})` : name];
    }),
  );
}

/** Where each tab was scrolled to, by id. */
export type ReadingPositions = ReadonlyMap<number, number>;

/** `positions` with the tab `id` scrolled to `top`. */
export function rememberPosition(
  positions: ReadingPositions,
  id: number,
  top: number,
): ReadingPositions {
  return new Map(positions).set(id, Math.max(0, top));
}

/** Where to scroll the tab `id` back to: its top when never left. */
export function positionOf(positions: ReadingPositions, id: number): number {
  return positions.get(id) ?? 0;
}

/** `positions` without the tab `id`, once it is closed. */
export function forgetPosition(positions: ReadingPositions, id: number): ReadingPositions {
  const next = new Map(positions);
  next.delete(id);
  return next;
}
