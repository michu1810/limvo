import { describe, expect, it } from "vitest";
import { historyCsv } from "./historyCsv";

const AT = Date.parse("2026-11-05T07:00:00Z");

describe("historyCsv", () => {
  it("writes past peaks, the previous period and the running one", () => {
    const csv = historyCsv(
      {
        claude: {
          resetsAt: "2026-11-10T07:00:00Z",
          readings: [{ at: AT, percent: 51.256 }],
          past: [{ resetsAt: "2026-10-27T07:00:00Z", peak: 80 }],
          previous: {
            resetsAt: "2026-11-03T07:00:00Z",
            readings: [{ at: AT - 86_400_000 * 3, percent: 12 }],
          },
        },
      },
      [{ providerId: "claude", name: "Claude" }],
    );
    expect(csv.split("\r\n")).toEqual([
      "account,name,period_resets_at,row,at,percent",
      "claude,Claude,2026-10-27T07:00:00Z,peak,2026-10-27T07:00:00Z,80",
      "claude,Claude,2026-11-03T07:00:00Z,reading,2026-11-02T07:00:00.000Z,12",
      "claude,Claude,2026-11-10T07:00:00Z,reading,2026-11-05T07:00:00.000Z,51.26",
      "",
    ]);
  });

  it("quotes names that need it and defuses formulas", () => {
    const csv = historyCsv({ "claude~2": { resetsAt: "x", readings: [{ at: AT, percent: 1 }] } }, [
      { providerId: "claude~2", name: '=HYPERLINK("a"), b' },
    ]);
    expect(csv).toContain(`claude~2,"'=HYPERLINK(""a""), b",x,reading`);
  });

  it("names an account it has no name for by its id", () => {
    const csv = historyCsv({ codex: { resetsAt: "x", readings: [{ at: AT, percent: 1 }] } }, []);
    expect(csv).toContain("codex,codex,x,reading");
  });
});
