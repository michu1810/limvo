import { describe, expect, it } from "vitest";
import { periodSummary } from "./summary";

const ENDED = "2026-11-10T07:00:00Z";
const WEEK = 7 * 24 * 3600;
const STARTED = "2026-11-03T07:00:00Z";
const past = [
  { resetsAt: "2026-10-27T07:00:00Z", peak: 60 },
  { resetsAt: "2026-11-03T07:00:00Z", peak: 80 },
];

describe("periodSummary", () => {
  it("compares the peak with the periods before and names the top project", () => {
    expect(periodSummary(91, ENDED, WEEK, past, { since: STARTED, name: "limvo" })).toEqual({
      peak: 91,
      average: 70,
      project: "limvo",
    });
  });

  it("leaves the finished period out of its own average", () => {
    const withIt = [...past, { resetsAt: ENDED, peak: 91 }];
    expect(periodSummary(91, ENDED, WEEK, withIt, undefined).average).toBe(70);
  });

  it("has no average until two periods came before", () => {
    expect(periodSummary(40, ENDED, WEEK, past.slice(0, 1), undefined).average).toBeNull();
  });

  it("names no project seen in another period", () => {
    const old = { since: "2026-10-27T07:00:00Z", name: "old" };
    expect(periodSummary(40, ENDED, WEEK, past, old).project).toBeNull();
    expect(periodSummary(40, ENDED, WEEK, past, { since: STARTED, name: "" }).project).toBeNull();
    expect(periodSummary(40, null, WEEK, past, { since: STARTED, name: "x" }).project).toBeNull();
  });
});
