import { describe, expect, it } from "vitest";
import { planFit } from "./planFit";

const periods = (...peaks: number[]) =>
  peaks.map((peak, index) => ({ resetsAt: `2026-10-${10 + index}T07:00:00Z`, peak }));

describe("planFit", () => {
  it("says nothing until there are enough periods", () => {
    expect(planFit(periods(100, 100, 100))).toBeNull();
  });

  it("counts the periods cut short when they are half or more", () => {
    expect(planFit(periods(100, 99, 60, 70))).toEqual({ kind: "short", count: 2, total: 4 });
  });

  it("counts the periods that left half the plan unused", () => {
    expect(planFit(periods(20, 35, 41, 49, 30, 70, 12, 22))).toEqual({
      kind: "roomy",
      under: 50,
      count: 7,
      total: 8,
    });
  });

  it("stays silent about a plan that fits", () => {
    expect(planFit(periods(60, 75, 82, 90, 55))).toBeNull();
  });

  it("does not call a plan roomy when it was cut short once", () => {
    expect(planFit(periods(20, 20, 20, 20, 20, 100))).toBeNull();
  });
});
