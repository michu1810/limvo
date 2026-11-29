import { describe, expect, it } from "vitest";
import { addReading, chartPoints, previousAt, previousPoints, type Reading, thin } from "./history";

const RESET = "2026-11-10T07:00:00Z";
const NEXT = "2026-11-17T07:00:00Z";
const WEEK = 7 * 24 * 3600;
const start = Date.parse(RESET) - WEEK * 1000;
const hour = 3600_000;

describe("addReading", () => {
  it("keeps readings of the running period", () => {
    let history = addReading(undefined, RESET, { at: start + hour, percent: 2 });
    history = addReading(history, RESET, { at: start + 2 * hour, percent: 5 });
    expect(history.readings.map((r) => r.percent)).toEqual([2, 5]);
  });

  it("starts over when the window resets", () => {
    const old = addReading(undefined, RESET, { at: start + hour, percent: 80 });
    const fresh = addReading(old, NEXT, { at: Date.parse(RESET) + hour, percent: 1 });
    expect(fresh).toEqual({
      resetsAt: NEXT,
      readings: [{ at: Date.parse(RESET) + hour, percent: 1 }],
      past: [{ resetsAt: RESET, peak: 80 }],
      previous: { resetsAt: RESET, readings: [{ at: start + hour, percent: 80 }] },
    });
  });

  it("carries the previous period through readings of the next", () => {
    const old = addReading(undefined, RESET, { at: start + hour, percent: 80 });
    let fresh = addReading(old, NEXT, { at: Date.parse(RESET) + hour, percent: 1 });
    fresh = addReading(fresh, NEXT, { at: Date.parse(RESET) + 2 * hour, percent: 3 });
    expect(fresh.previous?.resetsAt).toBe(RESET);
    // A nudged reset time keeps it too.
    const nudged = new Date(Date.parse(NEXT) + 60_000).toISOString();
    expect(
      addReading(fresh, nudged, { at: Date.parse(RESET) + 3 * hour, percent: 4 }).previous,
    ).toEqual(fresh.previous);
  });

  it("thins a busy period out instead of losing its start", () => {
    let history: ReturnType<typeof addReading> | undefined;
    for (let minute = 0; minute < 2000; minute++)
      history = addReading(history, RESET, { at: start + minute * 60_000, percent: minute / 20 });
    const readings = history?.readings ?? [];
    expect(readings.length).toBeLessThanOrEqual(600);
    expect(readings[0]?.at).toBe(start);
    expect(readings.at(-1)?.at).toBe(start + 1999 * 60_000);
  });

  it("keeps the peak of each finished period, the last eight", () => {
    let history: ReturnType<typeof addReading> | undefined;
    for (let week = 0; week < 10; week++) {
      const reset = new Date(Date.parse(RESET) + week * WEEK * 1000).toISOString();
      const begin = Date.parse(reset) - WEEK * 1000;
      history = addReading(history, reset, { at: begin + hour, percent: week });
      history = addReading(history, reset, { at: begin + 2 * hour, percent: week * 10 });
    }
    expect(history?.past?.map((period) => period.peak)).toEqual([10, 20, 30, 40, 50, 60, 70, 80]);
    expect(history?.readings.at(-1)?.percent).toBe(90);
  });

  it("leaves no past entry when the headline switches quota mid-period", () => {
    const old = addReading(undefined, RESET, { at: start + hour, percent: 40 });
    const otherQuota = new Date(Date.parse(RESET) + 3 * 24 * hour).toISOString();
    const twoDaysBefore = Date.parse(RESET) - 2 * 24 * hour;
    const next = addReading(old, otherQuota, { at: twoDaysBefore, percent: 12 });
    expect(next.past).toBeUndefined();
  });

  it("does not take a nudged reset time for a new period", () => {
    const old = addReading(undefined, RESET, { at: start + hour, percent: 40 });
    const nudged = new Date(Date.parse(RESET) + 60_000).toISOString();
    const next = addReading(old, nudged, { at: start + 2 * hour, percent: 41 });
    expect(next.past).toBeUndefined();
  });

  it("folds repeated values that come close together", () => {
    let history = addReading(undefined, RESET, { at: start, percent: 5 });
    history = addReading(history, RESET, { at: start + 5 * 60_000, percent: 5 });
    history = addReading(history, RESET, { at: start + 45 * 60_000, percent: 5 });
    expect(history.readings).toHaveLength(2);
  });

  it("ignores readings that arrive out of order", () => {
    const history = addReading(undefined, RESET, { at: start + 2 * hour, percent: 5 });
    expect(addReading(history, RESET, { at: start + hour, percent: 4 })).toBe(history);
  });
});

describe("chartPoints", () => {
  it("runs from an empty start through the history to now", () => {
    const history = addReading(undefined, RESET, { at: start + 42 * hour, percent: 20 });
    const points = chartPoints(history, RESET, WEEK, { at: start + 84 * hour, percent: 50 });
    expect(points).toEqual([
      { x: 0, y: 0 },
      { x: 0.25, y: 20 },
      { x: 0.5, y: 50 },
    ]);
  });

  it("ignores history from another period", () => {
    const history = addReading(undefined, NEXT, { at: start + hour, percent: 9 });
    expect(chartPoints(history, RESET, WEEK, { at: start + 84 * hour, percent: 50 })).toHaveLength(
      2,
    );
  });
});

describe("thin", () => {
  const readings: Reading[] = Array.from({ length: 1000 }, (_, index) => ({
    at: index,
    percent: index / 10,
  }));

  it("keeps the first reading and the recent ones as they are", () => {
    const kept = thin(readings, 160);
    expect(kept.length).toBeLessThanOrEqual(160);
    expect(kept[0]).toEqual(readings[0]);
    expect(kept.slice(-40)).toEqual(readings.slice(-40));
  });

  it("leaves a short list alone", () => {
    expect(thin(readings.slice(0, 10), 160)).toEqual(readings.slice(0, 10));
  });
});

describe("previousPoints", () => {
  const previous = {
    resetsAt: RESET,
    readings: [
      { at: start + 42 * hour, percent: 30 },
      { at: start + 84 * hour, percent: 60 },
    ],
  };

  it("lays the previous period over the running one", () => {
    const history = { resetsAt: NEXT, readings: [], previous };
    expect(previousPoints(history, NEXT, WEEK)).toEqual([
      { x: 0, y: 0 },
      { x: 0.25, y: 30 },
      { x: 0.5, y: 60 },
    ]);
  });

  it("only compares with the period just before", () => {
    const later = new Date(Date.parse(NEXT) + 3 * WEEK * 1000).toISOString();
    expect(previousPoints({ resetsAt: later, readings: [], previous }, later, WEEK)).toBeNull();
    expect(previousPoints({ resetsAt: NEXT, readings: [] }, NEXT, WEEK)).toBeNull();
    expect(previousPoints({ resetsAt: NEXT, readings: [], previous }, RESET, WEEK)).toBeNull();
  });
});

describe("previousAt", () => {
  const points = [
    { x: 0, y: 0 },
    { x: 0.25, y: 30 },
    { x: 0.5, y: 60 },
  ];

  it("reads between the readings around a point", () => {
    expect(previousAt(points, 0.375)).toBeCloseTo(45);
    expect(previousAt(points, 0.25)).toBe(30);
  });

  it("says nothing past the last reading", () => {
    expect(previousAt(points, 0.7)).toBeNull();
  });
});
