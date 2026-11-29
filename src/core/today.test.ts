import { describe, expect, it } from "vitest";
import type { WindowHistory } from "./history";
import { dayPlan, localDay, todayWarningDue } from "./today";

const HOUR = 3600_000;
const WEEK = 7 * 24 * 3600;
/** 15:00 local time, wherever the tests run. */
const NOW = new Date(2026, 10, 26, 15, 0);
const MIDNIGHT = new Date(2026, 10, 26, 0, 0).getTime();

function weekly(percent: number, resetsAt: number) {
  return {
    kind: "weekly" as const,
    percent,
    resetsAt: new Date(resetsAt).toISOString(),
    periodSeconds: WEEK,
  };
}

function history(resetsAt: number, readings: [number, number][]): WindowHistory {
  return {
    resetsAt: new Date(resetsAt).toISOString(),
    readings: readings.map(([at, percent]) => ({ at, percent })),
  };
}

describe("dayPlan", () => {
  it("counts today from the last reading before midnight", () => {
    const resetsAt = MIDNIGHT + 4 * 24 * HOUR;
    const plan = dayPlan(
      weekly(46, resetsAt),
      history(resetsAt, [
        [MIDNIGHT - 5 * HOUR, 31],
        [MIDNIGHT - 20 * 60_000, 40],
        [MIDNIGHT + 9 * HOUR, 43],
      ]),
      NOW,
    );
    expect(plan?.used).toBeCloseTo(6);
    // 60% left over four days: 15% a day.
    expect(plan?.planned).toBeCloseTo(15);
  });

  it("starts a period that began today from nothing", () => {
    const periodStart = MIDNIGHT + 6 * HOUR;
    const plan = dayPlan(weekly(4, periodStart + WEEK * 1000), undefined, NOW);
    expect(plan?.used).toBe(4);
    // The 18 hours to midnight out of 168.
    expect(plan?.planned).toBeCloseTo((100 * 18) / 168);
  });

  it("gives the whole rest to the day the limit resets", () => {
    const resetsAt = MIDNIGHT + 20 * HOUR;
    const plan = dayPlan(weekly(90, resetsAt), history(resetsAt, [[MIDNIGHT - HOUR, 80]]), NOW);
    expect(plan?.used).toBeCloseTo(10);
    expect(plan?.planned).toBeCloseTo(20);
  });

  it("does not guess where the day started", () => {
    const resetsAt = MIDNIGHT + 4 * 24 * HOUR;
    // Limvo started this morning.
    expect(dayPlan(weekly(46, resetsAt), history(resetsAt, [[MIDNIGHT + 8 * HOUR, 44]]), NOW)).toBe(
      null,
    );
    // The last reading is from the day before yesterday.
    expect(
      dayPlan(weekly(46, resetsAt), history(resetsAt, [[MIDNIGHT - 30 * HOUR, 20]]), NOW),
    ).toBeNull();
    // The readings belong to the period before.
    expect(
      dayPlan(weekly(46, resetsAt), history(resetsAt - WEEK * 1000, [[MIDNIGHT - HOUR, 40]]), NOW),
    ).toBeNull();
  });

  it("has nothing to say for a session, a spent limit or a window without a clock", () => {
    const resetsAt = MIDNIGHT + 4 * 24 * HOUR;
    const before = history(resetsAt, [[MIDNIGHT - HOUR, 100]]);
    expect(dayPlan({ ...weekly(46, resetsAt), kind: "session" }, before, NOW)).toBeNull();
    expect(dayPlan(weekly(100, resetsAt), before, NOW)).toBeNull();
    expect(dayPlan({ ...weekly(46, resetsAt), resetsAt: null }, before, NOW)).toBeNull();
  });

  it("counts nothing used when the limit went down", () => {
    const resetsAt = MIDNIGHT + 4 * 24 * HOUR;
    const plan = dayPlan(weekly(38, resetsAt), history(resetsAt, [[MIDNIGHT - HOUR, 40]]), NOW);
    expect(plan?.used).toBe(0);
  });
});

describe("todayWarningDue", () => {
  const over = { used: 8, planned: 5 };

  it("warns once a day while the pace is a worry", () => {
    expect(todayWarningDue(over, "running_hot", undefined, NOW)).toBe(true);
    expect(todayWarningDue(over, "tight", localDay(new Date(NOW.getTime() - 24 * HOUR)), NOW)).toBe(
      true,
    );
    expect(todayWarningDue(over, "running_hot", localDay(NOW), NOW)).toBe(false);
  });

  it("stays quiet on a calm week or within the share", () => {
    expect(todayWarningDue(over, "on_track", undefined, NOW)).toBe(false);
    expect(todayWarningDue({ used: 4, planned: 5 }, "running_hot", undefined, NOW)).toBe(false);
    expect(todayWarningDue(null, "running_hot", undefined, NOW)).toBe(false);
  });
});

describe("localDay", () => {
  it("names the local date", () => {
    expect(localDay(new Date(2026, 0, 5, 23, 59))).toBe("2026-01-05");
  });
});
