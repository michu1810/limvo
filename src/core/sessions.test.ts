import { describe, expect, it } from "vitest";
import { evaluateSession, nextSessionCheck, type SessionMemory } from "./sessions";

const RESET = "2026-11-05T12:00:00Z";
const NEXT = "2026-11-05T17:00:00Z";
const before = new Date("2026-11-05T11:00:00Z");
const justAfter = new Date("2026-11-05T12:04:00Z");
const longAfter = new Date("2026-11-05T15:00:00Z");

describe("evaluateSession", () => {
  it("starts remembering a session it sees", () => {
    const result = evaluateSession({ percent: 40, resetsAt: RESET }, null, before);
    expect(result).toEqual({ announce: false, memory: { resetsAt: RESET, peak: 40 } });
  });

  it("keeps the peak of a running session", () => {
    const memory: SessionMemory = { resetsAt: RESET, peak: 95 };
    const result = evaluateSession({ percent: 60, resetsAt: RESET }, memory, before);
    expect(result.memory).toEqual({ resetsAt: RESET, peak: 95 });
    expect(result.announce).toBe(false);
  });

  it("announces a full session once its reset passed, even when the service reports none", () => {
    const memory: SessionMemory = { resetsAt: RESET, peak: 100 };
    expect(evaluateSession(null, memory, justAfter)).toEqual({ announce: true, memory: null });
  });

  it("announces when the next session already started", () => {
    const memory: SessionMemory = { resetsAt: RESET, peak: 92 };
    const result = evaluateSession({ percent: 3, resetsAt: NEXT }, memory, justAfter);
    expect(result).toEqual({ announce: true, memory: { resetsAt: NEXT, peak: 3 } });
  });

  it("says nothing about a quiet session", () => {
    const memory: SessionMemory = { resetsAt: RESET, peak: 50 };
    expect(evaluateSession(null, memory, justAfter).announce).toBe(false);
  });

  it("says nothing about a reset the computer slept through", () => {
    const memory: SessionMemory = { resetsAt: RESET, peak: 100 };
    expect(evaluateSession(null, memory, longAfter)).toEqual({ announce: false, memory: null });
  });

  it("does not take a reading of the ended session for the next one", () => {
    const memory: SessionMemory = { resetsAt: RESET, peak: 100 };
    const result = evaluateSession({ percent: 100, resetsAt: RESET }, memory, justAfter);
    expect(result).toEqual({ announce: true, memory: null });
  });

  it("announces an ended session once, however often its old reading comes back", () => {
    const stale = { percent: 95, resetsAt: RESET };
    let memory: SessionMemory | null = { resetsAt: RESET, peak: 95 };
    const announced = [0, 60_000, 120_000, 180_000].map((offset) => {
      const result = evaluateSession(stale, memory, new Date(Date.parse(RESET) + 1000 + offset));
      memory = result.memory;
      return result.announce;
    });
    expect(announced).toEqual([true, false, false, false]);
  });

  it("does not start watching a session that is already over", () => {
    expect(evaluateSession({ percent: 100, resetsAt: RESET }, null, justAfter).memory).toBeNull();
  });

  it("follows a reset the service moved after it passed, and announces it once", () => {
    let memory: SessionMemory | null = { resetsAt: RESET, peak: 95 };
    const moved = "2026-11-05T12:05:00Z";
    const first = evaluateSession(
      { percent: 95, resetsAt: moved },
      memory,
      new Date("2026-11-05T12:00:30Z"),
    );
    expect(first).toEqual({ announce: false, memory: { resetsAt: moved, peak: 95 } });
    memory = first.memory;
    const second = evaluateSession(null, memory, new Date("2026-11-05T12:05:30Z"));
    expect(second).toEqual({ announce: true, memory: null });
  });

  it("keeps the session while the service briefly reports none", () => {
    const memory: SessionMemory = { resetsAt: RESET, peak: 97 };
    expect(evaluateSession(null, memory, before)).toEqual({ announce: false, memory });
  });

  it("follows a small adjustment of the reset time", () => {
    const memory: SessionMemory = { resetsAt: RESET, peak: 97 };
    const adjusted = "2026-11-05T12:10:00Z";
    const result = evaluateSession({ percent: 80, resetsAt: adjusted }, memory, before);
    expect(result.memory).toEqual({ resetsAt: adjusted, peak: 97 });
  });
});

describe("nextSessionCheck", () => {
  it("picks the earliest reset ahead of a session worth announcing", () => {
    const memories = {
      claude: { resetsAt: NEXT, peak: 95 },
      codex: { resetsAt: RESET, peak: 99 },
      quiet: { resetsAt: "2026-11-05T11:30:00Z", peak: 10 },
      none: null,
    };
    expect(nextSessionCheck(memories, before)).toBe(Date.parse(RESET));
    expect(nextSessionCheck(memories, justAfter)).toBe(Date.parse(NEXT));
    expect(nextSessionCheck({}, before)).toBeNull();
  });
});
