import { describe, expect, it } from "vitest";
import { currentMatch, searchStatus } from "./search";

describe("searchStatus", () => {
  it("shows the current match among all", () => {
    expect(searchStatus("cat", { current: 1, total: 3 })).toBe("1 of 3");
    expect(searchStatus("cat", { current: 3, total: 3 })).toBe("3 of 3");
  });

  it("says there is no result when nothing matches", () => {
    expect(searchStatus("bird", { current: 0, total: 0 })).toBe("No results");
  });

  it("shows nothing before a query is typed", () => {
    expect(searchStatus("", { current: 0, total: 0 })).toBe("");
  });

  it("counts the matches when none is selected", () => {
    expect(searchStatus("cat", { current: 0, total: 3 })).toBe("3 results");
    expect(searchStatus("cat", { current: 0, total: 1 })).toBe("1 result");
  });

  it("marks a total cut at the counting limit", () => {
    expect(searchStatus("a", { current: 2, total: 1000, capped: true })).toBe("2 of 1000+");
    expect(searchStatus("a", { current: 0, total: 1000, capped: true })).toBe("1000+ results");
  });
});

describe("currentMatch", () => {
  const matches = [
    { from: 4, to: 7 },
    { from: 12, to: 15 },
    { from: 20, to: 23 },
  ];

  it("finds the selected match", () => {
    expect(currentMatch(matches, 4, 7)).toBe(1);
    expect(currentMatch(matches, 12, 15)).toBe(2);
    expect(currentMatch(matches, 20, 23)).toBe(3);
  });

  it("gives 0 when the selection is not a match", () => {
    expect(currentMatch(matches, 0, 0)).toBe(0);
    expect(currentMatch(matches, 12, 13)).toBe(0);
    expect(currentMatch([], 4, 7)).toBe(0);
  });
});
