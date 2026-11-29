import { useEffect, useRef } from "react";
import { bridge, type Settings } from "../bridge";
import {
  type Alert,
  type AlertMemory,
  evaluate,
  headlinePolicy,
  SECONDARY_POLICY,
} from "../core/alerts";
import type { WindowHistory } from "../core/history";
import { computePace, usageBudget } from "../core/pace";
import { limitKey, visibleReports } from "../core/pins";
import type { ProviderReport, UsageWindow } from "../core/snapshot";
import { dayPlan, localDay, todayWarningDue } from "../core/today";
import { type I18n, useI18n } from "../i18n/I18nProvider";
import { headlineLabel, windowLabel } from "./labels";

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
    const headline = headlinePolicy(settings.notifyLevels, settings.notifyForecast);

    for (const report of reports) {
      const snapshot = report.snapshot;
      if (report.state !== "ok" || !snapshot) continue;
      const prefix = named ? `${report.providerName}: ` : "";
      const watched = [
        ...(snapshot.headline
          ? [
              {
                window: snapshot.headline,
                policy: headline,
                label: headlineLabel(snapshot.headline, i18n),
              },
            ]
          : []),
        ...snapshot.windows.map((window) => ({
          window,
          policy: SECONDARY_POLICY,
          label: windowLabel(window, i18n),
        })),
      ];

      for (const { window, policy, label } of watched) {
        const key = limitKey(report.providerId, window.id);
        // Before several services, memory was keyed by window alone; that was Claude.
        const previous =
          memory[key] ?? (report.providerId === "claude" ? memory[window.id] : undefined);
        const result = evaluate(window, previous, policy, now);
        memory[key] = result.memory;
        // Memory is always updated, so turning notifications back on never replays old news.
        if (result.alert && settings.notifications)
          bridge.notify(toast(result.alert, window, `${prefix}${label}`, now, i18n));
      }
    }
    save(memory);
    warnAboutToday(reports, settings, latestHistories.current, now, named, i18n);
  }, [reports, settings, i18n]);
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
    if (!settings.notifications || !settings.notifyForecast) continue;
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
