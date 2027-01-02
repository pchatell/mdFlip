/**
 * Preview and edit modes (#27, ADR 0018): the mode each tab is in, the
 * label and icon of the mode toggle (docs/style-guide.md, "Interface"), its
 * Ctrl+E shortcut, and the screen once an edited text is rendered.
 */
import type { Screen } from "./document";
import type { TabKey } from "./tabs";

/** What a tab shows: the rendered document, or its source text. */
export type Mode = "preview" | "edit";

/** A document opens in preview mode. */
export const DEFAULT_MODE: Mode = "preview";

/** The mode of each tab, by id; a tab missing from it is in the default mode. */
export type Modes = ReadonlyMap<number, Mode>;

/** The mode of the tab `id`. */
export function modeOf(modes: Modes, id: number): Mode {
  return modes.get(id) ?? DEFAULT_MODE;
}

/** The other mode. */
export function toggledMode(mode: Mode): Mode {
  return mode === "preview" ? "edit" : "preview";
}

/** `modes` with the tab `id` in `mode`. */
export function withMode(modes: Modes, id: number, mode: Mode): Modes {
  return new Map(modes).set(id, mode);
}

/** `modes` without the tab `id`, once it is closed. */
export function forgetMode(modes: Modes, id: number): Modes {
  const next = new Map(modes);
  next.delete(id);
  return next;
}

/** The Lucide icons the toggle shows. */
export type ModeIcon = "pencil" | "book-open";

/** What the mode toggle shows: its label (the `aria-label` and the tooltip) and icon. */
export interface ModeToggle {
  label: string;
  icon: ModeIcon;
}

/** The toggle offers the other mode: Edit in preview, Read in edit mode. */
export function modeToggle(mode: Mode): ModeToggle {
  return mode === "preview"
    ? { label: "Edit (Ctrl+E)", icon: "pencil" }
    : { label: "Read (Ctrl+E)", icon: "book-open" };
}

/** Whether a keyboard event is Ctrl+E, which toggles the mode. */
export function modeShortcut(event: TabKey): boolean {
  return (
    event.key.toLowerCase() === "e" &&
    event.ctrlKey &&
    !event.shiftKey &&
    !event.altKey &&
    !event.metaKey
  );
}

/**
 * The screen once the text edited in the tab `id` is rendered: the tab
 * holds `content`, the text the editor opens with next time, and shows
 * `html`. An id that names no open document (a tab closed meanwhile)
 * changes nothing. Nothing is saved to disk.
 */
export function afterEdit(screen: Screen, id: number, content: string, html: string): Screen {
  if (!screen.documents.some((document) => document.id === id)) {
    return screen;
  }
  return {
    ...screen,
    documents: screen.documents.map((document) =>
      document.id === id ? { ...document, content, html } : document,
    ),
  };
}
