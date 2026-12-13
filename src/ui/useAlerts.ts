import { useEffect, useRef } from "react";
import { bridge, type Settings } from "../bridge";
import {
  type Alert,
  type AlertMemory,
  evaluate,
  headlinePolicy,
  mayNotify,
  SECONDARY_POLICY,
} from "../core/alerts";
import type { WindowHistory } from "../core/history";
import { computePace, usageBudget } from "../core/pace";
import { limitKey, visibleReports } from "../core/pins";
import {
  evaluateSession,
  nextSessionCheck,
  type SessionMemory,
  sessionWindow,
} from "../core/sessions";
import type { ProviderReport, UsageWindow } from "../core/snapshot";
import { periodSummary } from "../core/summary";
import { dayPlan, localDay, todayWarningDue } from "../core/today";
import { type I18n, useI18n } from "../i18n/I18nProvider";
import { headlineLabel, windowLabel } from "./labels";
import { loadTopProjects } from "./useLocalUsage";

const STORAGE_KEY = "limvo.alerts.v1";

/**
 * Turns fresh readings into Windows notifications. Runs in the flyout
 * window, which lives for the whole session whether or not it is visible.
 * With several services signed in, each title names its service.
 */
export function useAlerts(
  reports: readonly ProviderReport[],
  settings: Settings | null,
  histories: Readonly<Record<string, WindowHistory>>,
) {
  const i18n = useI18n();
  // Read through a ref: a new reading of the history alone is no reason to evaluate again.
  const latestHistories = useRef(histories);
  latestHistories.current = histories;

  useEffect(() => {
    if (!settings) return;
    const memory = load();
    const named = visibleReports(reports).length > 1;
    const now = new Date();
    const headline = headlinePolicy(
      settings.notifyLevels,
      settings.notifyForecast,
      settings.notifySummary,
    );
    const topProjects = loadTopProjects();

    for (const report of reports) {
      const snapshot = report.snapshot;
      if (report.state !== "ok" || !snapshot) continue;
      const prefix = named ? `${report.providerName}: ` : "";
      const allowed = mayNotify(settings, report.serviceId, now);
      const watched = [
        ...(snapshot.headline
          ? [
              {
                window: snapshot.headline,
                policy: headline,
                label: headlineLabel(snapshot.headline, i18n),
                isHeadline: true,
              },
            ]
          : []),
        ...snapshot.windows.map((window) => ({
          window,
          policy: SECONDARY_POLICY,
          label: windowLabel(window, i18n),
          isHeadline: false,
        })),
      ];

      for (const { window, policy, label, isHeadline } of watched) {
        const key = limitKey(report.providerId, window.id);
        // Before several services, memory was keyed by window alone; that was Claude.
        const previous =
          memory[key] ?? (report.providerId === "claude" ? memory[window.id] : undefined);
        const result = evaluate(window, previous, policy, now);
        memory[key] = result.memory;
        // Memory is always updated, so turning notifications back on never replays old news.
        if (!result.alert || !allowed) continue;
        // A session's end is told by the clock below, on time even when the
        // service stops reporting it; this one would repeat it, or come hours late.
        if (result.alert.kind === "reset" && window.kind === "session") continue;
        const message = toast(result.alert, window, `${prefix}${label}`, now, i18n);
        if (result.alert.kind === "reset" && result.alert.summary && isHeadline) {
          const summary = periodSummary(
            result.alert.peak,
            result.alert.endedAt,
            window.periodSeconds,
            latestHistories.current[report.providerId]?.past ?? [],
            topProjects[report.providerId],
          );
          message.body = summaryBody(summary, i18n);
        }
        bridge.notify(message);
      }
    }
    save(memory);
    warnAboutToday(reports, settings, latestHistories.current, now, named, i18n);
    const sessions = announceSessionResets(reports, settings, now, named, i18n);

    // Read again as the next busy session resets, so its notification is on time.
    const at = nextSessionCheck(sessions, now);
    if (at === null || !settings.notifySession) return;
    const timer = setTimeout(
      () => void bridge.refresh(),
      at - now.getTime() + SESSION_CHECK_DELAY_MS,
    );
    return () => clearTimeout(timer);
  }, [reports, settings, i18n]);
}

/** After a reset, give the service a moment to report the new session. */
const SESSION_CHECK_DELAY_MS = 30_000;
const SESSIONS_KEY = "limvo.sessions.v1";

/**
 * Tells when a five-hour session that got close to its limit is over, so
 * the user knows they can get back to work. Returns the sessions it keeps
 * watching.
 */
function announceSessionResets(
  reports: readonly ProviderReport[],
  settings: Settings,
  now: Date,
  named: boolean,
  i18n: I18n,
): Record<string, SessionMemory | null> {
  const memory = loadSessions();
  for (const report of reports) {
    const snapshot = report.snapshot;
    // Only a fresh reading says a session is missing; a failed one says nothing.
    if (report.state !== "ok" || !snapshot) continue;
    const window = sessionWindow(snapshot.headline, snapshot.windows);
    const result = evaluateSession(window, memory[report.providerId] ?? null, now);
    memory[report.providerId] = result.memory;
    if (!result.announce || !settings.notifySession) continue;
    if (!mayNotify(settings, report.serviceId, now)) continue;
    const prefix = named ? `${report.providerName}: ` : "";
    const label = i18n.t("windowSession");
    bridge.notify({
      title: i18n.t("notifyResetTitle", { window: `${prefix}${label}` }),
      body: i18n.t("notifySessionResetBody"),
    });
  }
  saveSessions(memory);
  return memory;
}

function loadSessions(): Record<string, SessionMemory | null> {
  try {
    const parsed: unknown = JSON.parse(localStorage.getItem(SESSIONS_KEY) ?? "{}");
    return parsed && typeof parsed === "object"
      ? (parsed as Record<string, SessionMemory | null>)
      : {};
  } catch {
    return {};
  }
}

function saveSessions(memory: Record<string, SessionMemory | null>) {
  try {
    localStorage.setItem(SESSIONS_KEY, JSON.stringify(memory));
  } catch {
    // Storage can be unavailable; the worst case is one missed or repeated notification.
  }
}

/** "Peak 87% · average 64% · most work in limvo", after the allowance is back. */
function summaryBody(summary: ReturnType<typeof periodSummary>, { t, format }: I18n): string {
  const parts = [
    t("summaryPeak", { percent: format.percent(summary.peak) }),
    ...(summary.average === null
      ? []
      : [t("summaryAverage", { percent: format.percent(summary.average) })]),
    ...(summary.project ? [t("summaryProject", { project: summary.project })] : []),
  ];
  return `${t("notifyResetBody")} ${parts.join(" · ")}`;
}

/**
 * Once a day per main limit, when today's use passed its even share while
 * the pace could empty the limit. Part of the pace warning, so it follows
 * the same switch.
 */
function warnAboutToday(
  reports: readonly ProviderReport[],
  settings: Settings,
  histories: Readonly<Record<string, WindowHistory>>,
  now: Date,
  named: boolean,
  i18n: I18n,
) {
  const warned = loadDays();
  let changed = false;
  for (const report of reports) {
    const headline = report.snapshot?.headline;
    if (report.state !== "ok" || !headline) continue;
    const plan = dayPlan(headline, histories[report.providerId], now);
    const key = limitKey(report.providerId, headline.id);
    if (!todayWarningDue(plan, computePace(headline, now)?.status, warned[key], now) || !plan)
      continue;
    warned[key] = localDay(now);
    changed = true;
    if (!mayNotify(settings, report.serviceId, now) || !settings.notifyForecast) continue;
    const { t, format } = i18n;
    const prefix = named ? `${report.providerName}: ` : "";
    bridge.notify({
      title: t("notifyTodayTitle", { window: `${prefix}${headlineLabel(headline, i18n)}` }),
      body: t("notifyTodayBody", {
        used: format.percentTenths(plan.used),
        planned: format.percentTenths(plan.planned),
      }),
    });
  }
  if (changed) saveDays(warned);
}

const DAYS_KEY = "limvo.today.v1";

/** The day each main limit was last warned about, as `YYYY-MM-DD`. */
function loadDays(): Record<string, string> {
  try {
    const parsed: unknown = JSON.parse(localStorage.getItem(DAYS_KEY) ?? "{}");
    return parsed && typeof parsed === "object" ? (parsed as Record<string, string>) : {};
  } catch {
    return {};
  }
}

function saveDays(days: Record<string, string>) {
  try {
    localStorage.setItem(DAYS_KEY, JSON.stringify(days));
  } catch {
    // Storage can be unavailable; the worst case is the warning once more that day.
  }
}

function toast(alert: Alert, window: UsageWindow, label: string, now: Date, { t, format }: I18n) {
  const when = window.resetsAt ? format.weekdayTime(new Date(window.resetsAt)) : "";
  switch (alert.kind) {
    case "threshold":
      return {
        title: t("notifyThresholdTitle", { window: label, percent: format.percent(alert.level) }),
        body: when ? t("notifyThresholdBody", { when }) : "",
      };
    case "reached":
      return {
        title: t("notifyReachedTitle", { window: label }),
        body: when ? t("notifyThresholdBody", { when }) : "",
      };
    case "reset":
      return { title: t("notifyResetTitle", { window: label }), body: t("notifyResetBody") };
    case "forecast": {
      const title = t("notifyForecastTitle", {
        window: label,
        when: format.weekdayTime(new Date(alert.runsOutAt)),
      });
      // The same budget the flyout shows, so the toast says what to do about it.
      const budget = usageBudget(window, now);
      if (!budget || !window.resetsAt) return { title, body: "" };
      const resetsAt = new Date(window.resetsAt);
      return {
        title,
        body: t(budget.unit === "day" ? "notifyForecastBodyDay" : "notifyForecastBodyHour", {
          day: budget.unit === "day" ? format.weekday(resetsAt) : format.weekdayTime(resetsAt),
          rate: format.percentTenths(budget.allowed),
        }),
      };
    }
  }
}

function load(): Record<string, AlertMemory> {
  try {
    const parsed: unknown = JSON.parse(localStorage.getItem(STORAGE_KEY) ?? "{}");
    return parsed && typeof parsed === "object" ? (parsed as Record<string, AlertMemory>) : {};
  } catch {
    return {};
  }
}

function save(memory: Record<string, AlertMemory>) {
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(memory));
  } catch {
    // Storage can be unavailable; the worst case is one repeated notification.
  }
}
