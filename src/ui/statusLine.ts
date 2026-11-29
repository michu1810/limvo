import type { StatusLine, StatusSegment, Tone } from "../bridge/types";
import type { WindowHistory } from "../core/history";
import { budgetWorthShowing, computePace, limitReachedAt, type PaceStatus } from "../core/pace";
import type { ProviderReport, Severity, UsageWindow } from "../core/snapshot";
import { type DayPlan, dayPlan } from "../core/today";
import type { I18n } from "../i18n/I18nProvider";
import { PACE_MESSAGE } from "./labels";

const SEVERITY_TONE: Record<Severity, Tone> = {
  normal: "normal",
  warning: "warning",
  critical: "critical",
};

const PACE_TONE: Record<PaceStatus, Tone> = {
  on_track: "good",
  tight: "warning",
  running_hot: "critical",
  limit_reached: "critical",
};

/**
 * The status line of each Claude account with a reading, in the order the
 * flyout lists them. It says what the flyout's headline says, in one line:
 * the limit, the pace, today against its share, when it runs out or resets,
 * the budget while it could run out, and the five-hour session.
 */
export function statusLines(
  reports: readonly ProviderReport[],
  now: Date,
  i18n: I18n,
  histories: Readonly<Record<string, WindowHistory>> = {},
): StatusLine[] {
  return reports.flatMap((report) => {
    const headline = report.snapshot?.headline;
    if (report.serviceId !== "claude" || !report.snapshot || !headline) return [];
    return [
      {
        providerId: report.providerId,
        segments: segments(
          report.providerName,
          headline,
          report.snapshot.windows,
          dayPlan(headline, histories[report.providerId], now),
          now,
          i18n,
        ),
      },
    ];
  });
}

function segments(
  name: string,
  headline: UsageWindow,
  windows: readonly UsageWindow[],
  today: DayPlan | null,
  now: Date,
  { t, format }: I18n,
): StatusSegment[] {
  const parts: StatusSegment[] = [
    { text: `${name} ${format.percent(headline.percent)}`, tone: SEVERITY_TONE[headline.severity] },
  ];
  const pace = computePace(headline, now);
  if (pace) parts.push({ text: t(PACE_MESSAGE[pace.status]), tone: PACE_TONE[pace.status] });
  if (today)
    parts.push({
      text: t("statusToday", {
        used: format.percentTenths(today.used),
        planned: format.percentTenths(today.planned),
      }),
      tone: today.used > today.planned ? "warning" : "muted",
    });

  const runsOutAt = limitReachedAt(headline, now);
  const resetsAt = headline.resetsAt ? new Date(headline.resetsAt) : null;
  if (runsOutAt) {
    parts.push({
      text: t("statusRunsOut", { when: format.weekdayTime(runsOutAt) }),
      tone: "warning",
    });
  } else if (resetsAt && resetsAt > now) {
    parts.push({ text: t("statusResets", { when: format.weekdayTime(resetsAt) }), tone: "muted" });
  }

  const budget = budgetWorthShowing(headline, now);
  if (budget)
    parts.push({
      text: t(budget.unit === "day" ? "budgetPerDay" : "budgetPerHour", {
        rate: format.percentTenths(budget.allowed),
      }),
      tone: "muted",
    });

  const session = windows.find((window) => window.kind === "session");
  if (session)
    parts.push({
      text: t("statusSession", { percent: format.percent(session.percent) }),
      tone: session.severity === "normal" ? "muted" : SEVERITY_TONE[session.severity],
    });
  return parts;
}
