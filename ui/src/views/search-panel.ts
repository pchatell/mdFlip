/**
 * The search and replace panel of the editor (#31, ADR 0018), over the
 * search state and commands of `@codemirror/search`. It replaces the stock
 * panel to show where the search stands ("1 of 3", "No results", from
 * `searchStatus` in `ui/src/core`) and to leave out what the story keeps out
 * of scope: regular expressions, case and whole-word options.
 *
 * Matching is literal and case-insensitive. Typing a query selects the first
 * match from the caret, which becomes the current occurrence that Replace
 * changes. Built with DOM calls and class names only: the CSP forbids inline
 * styles, and `editor.css` styles the panel.
 */
import {
  closeSearchPanel,
  findNext,
  findPrevious,
  getSearchQuery,
  replaceAll,
  replaceNext,
  SearchQuery,
  setSearchQuery,
} from "@codemirror/search";
import { EditorSelection, type EditorState } from "@codemirror/state";
import { runScopeHandlers, type EditorView, type Panel, type ViewUpdate } from "@codemirror/view";
import { mount } from "svelte";
import {
  currentMatch,
  MAX_COUNTED_MATCHES,
  searchStatus,
  type MatchRange,
  type SearchCount,
} from "../core";
import Icon from "./icons/Icon.svelte";

/** A literal, case-insensitive query, as #31 asks. */
function literalQuery(search: string, replace: string): SearchQuery {
  return new SearchQuery({ search, replace, literal: true, caseSensitive: false });
}

/** The matches of `query` in the document, in order, at most `MAX_COUNTED_MATCHES` + 1. */
function findMatches(state: EditorState, query: SearchQuery): MatchRange[] {
  const matches: MatchRange[] = [];
  if (!query.valid) {
    return matches;
  }
  const cursor = query.getCursor(state);
  for (let next = cursor.next(); !next.done; next = cursor.next()) {
    matches.push({ from: next.value.from, to: next.value.to });
    if (matches.length > MAX_COUNTED_MATCHES) {
      break;
    }
  }
  return matches;
}

/** The first match at or after `from`, wrapping around to the start. */
function matchFrom(matches: readonly MatchRange[], from: number): MatchRange | undefined {
  return matches.find((match) => match.from >= from) ?? matches[0];
}

function element<K extends keyof HTMLElementTagNameMap>(
  tag: K,
  attributes: Record<string, string>,
  text?: string,
): HTMLElementTagNameMap[K] {
  const node = document.createElement(tag);
  for (const [name, value] of Object.entries(attributes)) {
    node.setAttribute(name, value);
  }
  if (text !== undefined) {
    node.textContent = text;
  }
  return node;
}

function button(label: string, name: string, run: () => void): HTMLButtonElement {
  const node = element("button", { type: "button", name, class: "cm-button" }, label);
  node.addEventListener("click", run);
  return node;
}

/** The panel, for the `createPanel` option of `search()`. */
export function createSearchPanel(view: EditorView): Panel {
  let query = getSearchQuery(view.state);
  let matches = findMatches(view.state, query);

  const searchField = element("input", {
    type: "text",
    class: "cm-textfield",
    name: "search",
    placeholder: "Find",
    "aria-label": "Find",
    "main-field": "true",
    autocomplete: "off",
    spellcheck: "false",
  });
  searchField.value = query.search;
  const replaceField = element("input", {
    type: "text",
    class: "cm-textfield",
    name: "replace",
    placeholder: "Replace with",
    "aria-label": "Replace",
    autocomplete: "off",
    spellcheck: "false",
  });
  replaceField.value = query.replace;
  const status = element("span", { role: "status", class: "cm-search-status" });

  const count = (): SearchCount => {
    const { from, to } = view.state.selection.main;
    const capped = matches.length > MAX_COUNTED_MATCHES;
    const counted = capped ? matches.slice(0, MAX_COUNTED_MATCHES) : matches;
    return { current: currentMatch(counted, from, to), total: counted.length, capped };
  };
  const showStatus = () => {
    status.textContent = searchStatus(query.search, count());
  };

  // Sends the fields to the search state; a new search string also selects
  // its first match from the caret, so that the status reads "1 of 3".
  const commit = () => {
    const next = literalQuery(searchField.value, replaceField.value);
    if (next.eq(query)) {
      return;
    }
    const searchChanged = next.search !== query.search;
    query = next;
    matches = findMatches(view.state, query);
    const first = searchChanged ? matchFrom(matches, view.state.selection.main.from) : undefined;
    view.dispatch({
      effects: setSearchQuery.of(query),
      ...(first && {
        selection: EditorSelection.single(first.from, first.to),
        scrollIntoView: true,
        userEvent: "select.search",
      }),
    });
    showStatus();
  };
  for (const field of [searchField, replaceField]) {
    field.addEventListener("input", commit);
  }

  const dom = element("div", {
    class: "cm-search mdflip-search",
    role: "search",
    "aria-label": "Search and replace",
  });
  dom.addEventListener("keydown", (event) => {
    if (runScopeHandlers(view, event, "search-panel")) {
      event.preventDefault();
    } else if (event.key === "Enter" && event.target === searchField) {
      event.preventDefault();
      (event.shiftKey ? findPrevious : findNext)(view);
    } else if (event.key === "Enter" && event.target === replaceField) {
      event.preventDefault();
      replaceNext(view);
    }
  });

  const findRow = element("div", { class: "mdflip-search-row" });
  findRow.append(
    searchField,
    status,
    button("Previous", "prev", () => findPrevious(view)),
    button("Next", "next", () => findNext(view)),
  );
  const replaceRow = element("div", { class: "mdflip-search-row" });
  replaceRow.append(
    replaceField,
    button("Replace", "replace", () => replaceNext(view)),
    button("Replace all", "replaceAll", () => replaceAll(view)),
  );
  const close = button("", "close", () => closeSearchPanel(view));
  close.setAttribute("aria-label", "Close search (Escape)");
  close.title = "Close search (Escape)";
  mount(Icon, { target: close, props: { name: "x", size: 14 } });
  close.classList.add("mdflip-search-close");
  dom.append(findRow, replaceRow, close);
  showStatus();

  return {
    dom,
    top: true,
    mount() {
      searchField.select();
    },
    update(update: ViewUpdate) {
      const stateQuery = getSearchQuery(update.state);
      let recount = update.docChanged;
      if (!stateQuery.eq(query)) {
        // A query set from outside the panel (Ctrl+F on a selection).
        query = literalQuery(stateQuery.search, stateQuery.replace);
        searchField.value = query.search;
        replaceField.value = query.replace;
        recount = true;
      }
      if (recount) {
        matches = findMatches(update.state, query);
      }
      if (recount || update.selectionSet) {
        showStatus();
      }
    },
  };
}
