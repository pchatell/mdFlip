/**
 * The view header above the document (docs/style-guide.md, "Interface"):
 * the file name it shows, and how the keyboard moves through the More
 * options menu.
 */
import { displayedDocument, type Screen } from "./document";

/**
 * The file name the view header shows: none while no file is open. From two
 * open documents on, the tabs take its place (see `showsTabs`).
 */
export function headerFileName(screen: Screen): string {
  return displayedDocument(screen)?.fileName ?? "";
}

/**
 * The index of the menu item the keyboard moves to from `current`, among
 * `count` items, or `null` when `key` does not move. The arrows wrap
 * around; with nothing focused yet, Down goes to the first item and Up to
 * the last.
 */
export function menuFocusAfter(key: string, current: number, count: number): number | null {
  if (count <= 0) {
    return null;
  }
  const last = count - 1;
  const known = current >= 0 && current <= last;
  switch (key) {
    case "ArrowDown":
      return known && current < last ? current + 1 : 0;
    case "ArrowUp":
      return known && current > 0 ? current - 1 : last;
    case "Home":
      return 0;
    case "End":
      return last;
    default:
      return null;
  }
}
