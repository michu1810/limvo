import { describe, expect, it } from "vitest";
import { hourGrid, type ProjectShare, projectRows } from "./localUsage";

const project = (name: string, share: number): ProjectShare => ({ name, share, models: [] });

describe("projectRows", () => {
  it("gives every project a row when they fit", () => {
    const projects = [project("a", 60), project("b", 30), project("c", 10)];
    expect(projectRows(projects)).toEqual({ rows: projects, rest: null });
  });

  it("never folds a single project into a row of its own", () => {
    const projects = [20, 20, 20, 20, 20].map((share, index) => project(`p${index}`, share));
    expect(projectRows(projects, 4).rest).toBeNull();
  });

  it("folds the rest beyond the largest few", () => {
    const projects = [40, 20, 15, 10, 8, 7].map((share, index) => project(`p${index}`, share));
    const { rows, rest } = projectRows(projects, 4);
    expect(rows.map((row) => row.name)).toEqual(["p0", "p1", "p2", "p3"]);
    expect(rest?.count).toBe(2);
    expect(rest?.share).toBeCloseTo(15);
  });

  it("folds projects below a percent whatever the count", () => {
    const { rows, rest } = projectRows([project("a", 99.5), project("b", 0.5)]);
    expect(rows.map((row) => row.name)).toEqual(["a"]);
    expect(rest).toEqual({ count: 1, share: 0.5 });
  });

  it("has nothing to show without projects", () => {
    expect(projectRows([])).toEqual({ rows: [], rest: null });
  });
});

describe("hourGrid", () => {
  // Tuesday 24 November 2026, local time.
  const tuesday = (hour: number) => new Date(2026, 10, 24, hour).getTime();

  it("files each hour under its weekday and local hour", () => {
    const grid = hourGrid(
      [
        { at: tuesday(21), share: 30 },
        { at: tuesday(21) + 7 * 24 * 3600_000, share: 20 },
        { at: tuesday(9), share: 50 },
      ],
      1,
    );
    // Monday first: Tuesday is the second row.
    expect(grid.rows[1]?.[21]).toBe(50);
    expect(grid.rows[1]?.[9]).toBe(50);
    expect(grid.max).toBe(50);
    expect(grid.peak).toEqual({ weekday: 2, hour: 9 });
  });

  it("starts the week where the locale does", () => {
    const grid = hourGrid([{ at: tuesday(10), share: 100 }], 0);
    expect(grid.rows[2]?.[10]).toBe(100);
  });

  it("is empty without work", () => {
    const grid = hourGrid([], 1);
    expect(grid.max).toBe(0);
    expect(grid.peak).toBeNull();
    expect(grid.rows.flat().every((share) => share === 0)).toBe(true);
  });
});
