import { describe, expect, it } from "vitest";
import type { ProviderReport, UsageWindow } from "../core/snapshot";
import { createFormatters } from "../i18n/format";
import type { I18n } from "../i18n/I18nProvider";
import { en } from "../i18n/locales/en";
import { fill } from "../i18n/resolve";
import { statusLines } from "./statusLine";

const i18n: I18n = {
  locale: en,
  t: (key, values) => fill(en.messages[key], values),
  format: createFormatters("en"),
};

const HOUR = 3600_000;
const NOW = new Date("2026-11-26T12:00:00Z");

function window(overrides: Partial<UsageWindow>): UsageWindow {
  return {
    id: "weekly_all",
    kind: "weekly",
    label: null,
    percent: 30,
    resetsAt: new Date(NOW.getTime() + 84 * HOUR).toISOString(),
    periodSeconds: 7 * 24 * 3600,
    severity: "normal",
    ...overrides,
  };
}

function report(
  headline: UsageWindow,
  windows: UsageWindow[] = [],
  serviceId = "claude",
): ProviderReport {
  return {
    providerId: serviceId,
    serviceId,
    providerName: serviceId === "claude" ? "Claude" : "Codex",
    state: "ok",
    detail: null,
    snapshot: {
      providerId: serviceId,
      providerName: "Claude",
      plan: null,
      fetchedAt: NOW.toISOString(),
      headline,
      windows,
      breakdown: [],
      extraUsage: null,
      usagePageUrl: null,
    },
  };
}

describe("statusLines", () => {
  it("says the limit, a calm pace and the reset", () => {
    const [line] = statusLines([report(window({ percent: 30 }))], NOW, i18n);
    expect(line?.segments.map((segment) => segment.text)).toEqual([
      "Claude 30%",
      "On track",
      `resets ${i18n.format.weekdayTime(new Date(NOW.getTime() + 84 * HOUR))}`,
    ]);
    expect(line?.segments[1]?.tone).toBe("good");
  });

  it("warns when the limit runs out early and gives the budget", () => {
    const [line] = statusLines([report(window({ percent: 80, severity: "warning" }))], NOW, i18n);
    const texts = line?.segments.map((segment) => segment.text) ?? [];
    expect(texts[0]).toBe("Claude 80%");
    expect(texts[1]).toBe("Running hot");
    expect(texts[2]).toMatch(/^runs out /);
    expect(texts[3]).toMatch(/a day$/);
    expect(line?.segments.map((segment) => segment.tone)).toEqual([
      "warning",
      "critical",
      "warning",
      "muted",
    ]);
  });

  it("adds the five-hour session", () => {
    const session = window({ id: "session", kind: "session", percent: 42 });
    const [line] = statusLines([report(window({}), [session])], NOW, i18n);
    expect(line?.segments.at(-1)).toEqual({ text: "5 hr 42%", tone: "muted" });
  });

  it("only speaks for Claude accounts with a reading", () => {
    expect(statusLines([report(window({}), [], "codex")], NOW, i18n)).toEqual([]);
    const signedOut = { ...report(window({})), snapshot: null };
    expect(statusLines([signedOut], NOW, i18n)).toEqual([]);
  });
});
