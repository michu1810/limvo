import type { LocalUsage } from "../core/localUsage";
import type { ProviderReport, UsageSnapshot } from "../core/snapshot";

const HOUR = 3600_000;
const WEEK_SECONDS = 7 * 24 * 3600;
const SESSION_SECONDS = 5 * 3600;

type ClaudeReport = Omit<ProviderReport, "providerId" | "serviceId" | "providerName">;

/**
 * Claude readings for development and screenshots, relative to `now` so they
 * never go stale. Select one with `?scenario=<name>` in the browser; a Codex
 * reading is added unless `?codex=off`.
 */
export const SCENARIOS = {
  reference: (now) => ok(claude(now, { percent: 51, resetInHours: 40, updatedMinutesAgo: 3 })),
  fresh: (now) =>
    ok(claude(now, { percent: 2, resetInHours: 167, updatedMinutesAgo: 0, codeShare: 100 })),
  tight: (now) => ok(claude(now, { percent: 46, resetInHours: 84, updatedMinutesAgo: 1 })),
  hot: (now) =>
    ok(claude(now, { percent: 78, resetInHours: 70, updatedMinutesAgo: 1, extraSpentCents: 1240 })),
  reached: (now) => ok(claude(now, { percent: 100, resetInHours: 5, updatedMinutesAgo: 2 })),
  offline: (now) => ({
    state: "offline",
    snapshot: claude(now, { percent: 51, resetInHours: 40, updatedMinutesAgo: 42 }),
    detail: null,
  }),
  auth: () => ({ state: "auth_required", snapshot: null, detail: null }),
  signedOut: () => ({ state: "no_credentials", snapshot: null, detail: null }),
  error: () => ({ state: "error", snapshot: null, detail: "HTTP 500" }),
  loading: () => ({ state: "loading", snapshot: null, detail: null }),
} satisfies Record<string, (now: Date) => ClaudeReport>;

export type ScenarioName = keyof typeof SCENARIOS;

/** Every provider's report for a scenario, in the order the core lists them. */
export function scenarioReports(
  name: ScenarioName,
  now: Date,
  withCodex: boolean,
  /** Adds Cursor and Antigravity, for screenshots of every service together. */
  withMore = false,
  /** Adds a second Claude account, signed in from another folder. */
  withAccount = false,
  /** Adds GitHub Copilot on its free plan. */
  withCopilot = false,
): ProviderReport[] {
  const reports: ProviderReport[] = [
    { providerId: "claude", serviceId: "claude", providerName: "Claude", ...SCENARIOS[name](now) },
  ];
  if (withAccount)
    reports.push({
      providerId: "claude~2",
      serviceId: "claude",
      providerName: "Claude · Praca",
      ...SCENARIOS.tight(now),
    });
  reports.push(
    withCodex
      ? {
          providerId: "codex",
          serviceId: "codex",
          providerName: "Codex",
          state: "ok",
          snapshot: codex(now),
          detail: null,
        }
      : {
          providerId: "codex",
          serviceId: "codex",
          providerName: "Codex",
          state: "no_credentials",
          snapshot: null,
          detail: null,
        },
  );
  for (const [providerId, providerName, snapshot] of [
    ["cursor", "Cursor", cursor(now)],
    ["antigravity", "Antigravity", antigravity(now)],
  ] as const)
    reports.push(
      withMore
        ? { providerId, serviceId: providerId, providerName, state: "ok", snapshot, detail: null }
        : {
            providerId,
            serviceId: providerId,
            providerName,
            state: "no_credentials",
            snapshot: null,
            detail: null,
          },
    );
  reports.push({
    providerId: "copilot",
    serviceId: "copilot",
    providerName: "GitHub Copilot",
    ...(withCopilot
      ? { state: "ok" as const, snapshot: copilot(now), detail: null }
      : { state: "no_credentials" as const, snapshot: null, detail: null }),
  });
  return reports;
}

function ok(value: UsageSnapshot): ClaudeReport {
  return { state: "ok", snapshot: value, detail: null };
}

interface Shape {
  percent: number;
  resetInHours: number;
  updatedMinutesAgo: number;
  /** Share of Claude Code in the breakdown; the rest goes to Cowork and Chats. */
  codeShare?: number;
  /** Extra usage spent, in cents of a 50 USD cap; omitted means extra usage is off. */
  extraSpentCents?: number;
}

const at = (now: Date, hours: number) => new Date(now.getTime() + hours * HOUR).toISOString();

function claude(now: Date, shape: Shape): UsageSnapshot {
  const codeShare = shape.codeShare ?? 51;
  const coworkShare = codeShare === 100 ? 0 : 100 - codeShare - 1;

  return {
    providerId: "claude",
    providerName: "Claude",
    plan: { id: "max_20x", label: "Max 20×" },
    fetchedAt: at(now, -shape.updatedMinutesAgo / 60),
    headline: {
      id: "weekly_all",
      kind: "weekly",
      label: null,
      percent: shape.percent,
      resetsAt: at(now, shape.resetInHours),
      periodSeconds: WEEK_SECONDS,
      severity: shape.percent >= 100 ? "critical" : shape.percent >= 80 ? "warning" : "normal",
    },
    windows: [
      {
        id: "scoped:fable",
        kind: "scoped",
        label: "Fable",
        percent: 0,
        resetsAt: at(now, shape.resetInHours),
        periodSeconds: WEEK_SECONDS,
        severity: "normal",
      },
    ],
    breakdown: [
      { key: "claude_code", label: "Claude Code", percent: codeShare },
      { key: "cowork", label: "Cowork", percent: coworkShare },
      { key: "chat", label: "Chats", percent: codeShare === 100 ? 0 : 1 },
    ],
    extraUsage:
      shape.extraSpentCents === undefined
        ? null
        : {
            usedMinor: shape.extraSpentCents,
            limitMinor: 5000,
            currency: "USD",
            exponent: 2,
            percent: shape.extraSpentCents / 50,
            severity: shape.extraSpentCents >= 4000 ? "warning" : "normal",
          },
    usagePageUrl: "https://claude.ai/settings/usage",
  };
}

const MONTH_SECONDS = 31 * 24 * 3600;

function cursor(now: Date): UsageSnapshot {
  const month = (id: string, label: string | null, percent: number) => ({
    id,
    kind: "monthly" as const,
    label,
    percent,
    resetsAt: at(now, 22 * 24),
    periodSeconds: MONTH_SECONDS,
    severity: percent >= 80 ? ("warning" as const) : ("normal" as const),
  });
  return {
    providerId: "cursor",
    providerName: "Cursor",
    plan: { id: "cursor_pro", label: "Pro" },
    fetchedAt: at(now, -1 / 60),
    headline: month("monthly_included", null, 34),
    windows: [month("monthly:auto", "Auto", 27), month("monthly:api", "API", 48)],
    breakdown: [],
    extraUsage: null,
    usagePageUrl: "https://cursor.com/dashboard?tab=usage",
  };
}

function copilot(now: Date): UsageSnapshot {
  const month = (id: string, label: string, percent: number) => ({
    id,
    kind: "monthly" as const,
    label,
    percent,
    resetsAt: at(now, 19 * 24),
    periodSeconds: 30 * 24 * 3600,
    severity: percent >= 80 ? ("warning" as const) : ("normal" as const),
  });
  return {
    providerId: "copilot",
    providerName: "GitHub Copilot",
    plan: { id: "copilot_free", label: "Free" },
    fetchedAt: at(now, -1 / 60),
    headline: month("monthly_chat", "Chat", 62),
    windows: [month("monthly_completions", "Completions", 18)],
    breakdown: [],
    extraUsage: null,
    usagePageUrl: "https://github.com/settings/copilot/features",
  };
}

function antigravity(now: Date): UsageSnapshot {
  const model = (name: string, percent: number) => ({
    id: `scoped:${name.toLowerCase().replace(/[^a-z0-9]/g, "_")}`,
    kind: "scoped" as const,
    label: name,
    percent,
    resetsAt: at(now, 96),
    periodSeconds: WEEK_SECONDS,
    severity: percent >= 80 ? ("warning" as const) : ("normal" as const),
  });
  return {
    providerId: "antigravity",
    providerName: "Antigravity",
    plan: { id: "antigravity_g1_plus_tier", label: "Google AI Plus" },
    fetchedAt: at(now, -3 / 60),
    headline: model("Gemini 3 Flash", 41),
    windows: [
      model("Claude Sonnet 4.6 (Thinking)", 18),
      model("Claude Opus 4.6 (Thinking)", 6),
      model("GPT-OSS 120B (Medium)", 0),
    ],
    breakdown: [],
    extraUsage: null,
    usagePageUrl: null,
  };
}

function codex(now: Date): UsageSnapshot {
  return {
    providerId: "codex",
    providerName: "Codex",
    plan: { id: "chatgpt_plus", label: "Plus" },
    fetchedAt: at(now, -2 / 60),
    headline: {
      id: "weekly_all",
      kind: "weekly",
      label: null,
      percent: 23,
      resetsAt: at(now, 120),
      periodSeconds: WEEK_SECONDS,
      severity: "normal",
    },
    windows: [
      {
        id: "session",
        kind: "session",
        label: null,
        percent: 61,
        resetsAt: at(now, 2),
        periodSeconds: SESSION_SECONDS,
        severity: "normal",
      },
    ],
    breakdown: [],
    extraUsage: null,
    usagePageUrl: "https://chatgpt.com/codex/settings/usage",
  };
}

/**
 * Projects and hours as the core would read them from the session files of a
 * Claude Code or Codex account; `null` for the other services. The hours
 * repeat a working week: mornings and late evenings on weekdays, a quiet
 * weekend.
 */
export function scenarioLocalUsage(
  report: ProviderReport | undefined,
  now: Date,
): LocalUsage | null {
  if (!report?.snapshot || (report.serviceId !== "claude" && report.serviceId !== "codex"))
    return null;
  const headline = report.snapshot.headline;
  const since =
    headline?.resetsAt && headline.periodSeconds
      ? new Date(Date.parse(headline.resetsAt) - headline.periodSeconds * 1000)
      : new Date(now.getTime() - 7 * 24 * HOUR);
  const span = 14 * 24;
  const start = Math.floor(now.getTime() / HOUR) * HOUR - span * HOUR;
  const weights: { at: number; weight: number }[] = [];
  for (let hour = 0; hour <= span; hour += 1) {
    const at = start + hour * HOUR;
    const local = new Date(at);
    const day = local.getDay();
    const clock = local.getHours();
    const weekday = day >= 1 && day <= 5;
    const weight =
      (weekday && clock >= 9 && clock < 12 ? 3 + (clock % 3) : 0) +
      (weekday && clock >= 20 && clock < 24 ? 5 + ((clock + day) % 4) : 0) +
      (day === 6 && clock >= 14 && clock < 16 ? 2 : 0);
    if (weight > 0 && at <= now.getTime()) weights.push({ at, weight });
  }
  const total = weights.reduce((sum, hour) => sum + hour.weight, 0);
  const claudeProjects = [
    project("shop-api", 46, [
      ["Opus 5.5", 81],
      ["Sonnet 5.5", 19],
    ]),
    project("limvo", 27, [
      ["Opus 5.5", 64],
      ["Fable 5.2", 36],
    ]),
    project("blog", 14, [["Sonnet 5.5", 100]]),
    project("dotfiles", 8, [["Haiku 5.5", 100]]),
    project("scratch", 3, [["Opus 5.5", 100]]),
    project("notes", 2, [["Sonnet 5.5", 100]]),
  ];
  return {
    source: report.serviceId === "claude" ? "claude_code" : "codex",
    since: since.toISOString(),
    projects:
      report.serviceId === "claude"
        ? claudeProjects
        : [
            project("shop-api", 71, [["gpt-5.5-codex", 100]]),
            project("limvo", 29, [["gpt-5.5-codex", 100]]),
          ],
    hours: weights.map(({ at, weight }) => ({ at, share: (weight / total) * 100 })),
    hoursSince: new Date(start).toISOString(),
    apiCostUsd: report.serviceId === "claude" ? 214.37 : null,
  };
}

function project(name: string, share: number, models: [string, number][]) {
  return { name, share, models: models.map(([model, part]) => ({ name: model, share: part })) };
}
