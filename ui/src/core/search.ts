/**
 * Search and replace in edit mode (#31, ADR 0018): the rules of the search
 * panel, free of CodeMirror, so that they are testable without a browser.
 */

/** A match of the search query in the text, `from` included, `to` excluded. */
export interface MatchRange {
  readonly from: number;
  readonly to: number;
}

/** Where the search stands: the current match (1-based, 0 for none) among the matches found. */
export interface SearchCount {
  readonly current: number;
  readonly total: number;
  /** True when the search stopped counting at its limit: there are more matches. */
  readonly capped?: boolean;
}

/** The most matches the panel counts; past it, the total reads "1000+". */
export const MAX_COUNTED_MATCHES = 1000;

/**
 * The position (1-based) of the selected range among `matches`, sorted by
 * position; 0 when the selection is not a match.
 */
export function currentMatch(matches: readonly MatchRange[], from: number, to: number): number {
  let low = 0;
  let high = matches.length - 1;
  while (low <= high) {
    const middle = (low + high) >> 1;
    const match = matches[middle];
    if (!match) {
      break;
    }
    if (match.from < from) {
      low = middle + 1;
    } else if (match.from > from) {
      high = middle - 1;
    } else {
      return match.to === to ? middle + 1 : 0;
    }
  }
  return 0;
}

/**
 * The status the search panel shows: nothing for an empty query, "No results"
 * when nothing matches, "1 of 3" when a match is selected, "3 results" when
 * none is.
 */
export function searchStatus(query: string, count: SearchCount): string {
  if (query === "") {
    return "";
  }
  if (count.total === 0) {
    return "No results";
  }
  const total = `${count.total}${count.capped ? "+" : ""}`;
  if (count.current === 0) {
    return count.total === 1 && !count.capped ? "1 result" : `${total} results`;
  }
  return `${count.current} of ${total}`;
}
