import type { WindowHistory } from "./history";
import type { UsageWindow } from "./snapshot";

/**
 * Today against an even share of the limit.
 *
 * The share is fixed at the start of the day: what was left of the limit at
 * midnight, spread evenly over the time to the reset. A share that moved with
 * every request would shrink as the day's use grew and never say "enough for
 * today". The day starts at local midnight, or at the reset if the period
 * began today.
 */
export interface DayPlan {
  /** Used since the day started, in percent of the limit. */
  used: number;
  /** Today's even share of what was left when the day started, in percent of the limit. */
  planned: number;
}

/** A reading this long before midnight still says where the day started. */
const BASELINE_REACH_MS = 12 * 3600_000;

/**
 * Today's use and share of `window`, or `null` when the day's start is
 * unknown: no reading before midnight in this period, a window without a
 * clock, or a five-hour session, which is shorter than a day.
 */
export function dayPlan(
  window: Pick<UsageWindow, "kind" | "percent" | "resetsAt" | "periodSeconds">,
  history: WindowHistory | undefined,
  now: Date,
): DayPlan | null {
  if (window.kind === "session" || !window.resetsAt || !window.periodSeconds) return null;
  const resetsAt = Date.parse(window.resetsAt);
  if (Number.isNaN(resetsAt) || resetsAt <= now.getTime()) return null;
  const periodStart = resetsAt - window.periodSeconds * 1000;

  const midnight = startOfDay(now);
  const nextMidnight = startOfDay(new Date(midnight.getTime() + 36 * 3600_000)).getTime();
  const dayStart = Math.max(midnight.getTime(), periodStart);
  const dayEnd = Math.min(nextMidnight, resetsAt);

  const baseline =
    dayStart === periodStart ? 0 : readingBefore(history, window.resetsAt, dayStart, periodStart);
  if (baseline === null || baseline >= 100) return null;

  return {
    used: Math.max(0, window.percent - baseline),
    planned: ((100 - baseline) * (dayEnd - dayStart)) / (resetsAt - dayStart),
  };
}

/** The last reading of this period at or before `instant`, if it is recent enough to stand for it. */
function readingBefore(
  history: WindowHistory | undefined,
  resetsAt: string,
  instant: number,
  periodStart: number,
): number | null {
  if (!history || history.resetsAt !== resetsAt) return null;
  let found: number | null = null;
  for (const reading of history.readings) {
    if (reading.at > instant) break;
    if (reading.at >= periodStart && reading.at >= instant - BASELINE_REACH_MS)
      found = reading.percent;
  }
  return found;
}

/** Local midnight of the day `instant` falls on. */
function startOfDay(instant: Date): Date {
  const day = new Date(instant);
  day.setHours(0, 0, 0, 0);
  return day;
}

/** The local date of `instant` as `YYYY-MM-DD`, to remember a day. */
export function localDay(instant: Date): string {
  const pad = (value: number) => String(value).padStart(2, "0");
  return `${instant.getFullYear()}-${pad(instant.getMonth() + 1)}-${pad(instant.getDate())}`;
}

/**
 * Whether to warn that today's share is used up: once a day, only while the
 * pace could empty the limit before the reset. On a calm week a busy day is
 * no news.
 */
export function todayWarningDue(
  plan: DayPlan | null,
  paceStatus: string | undefined,
  lastWarned: string | undefined,
  now: Date,
): boolean {
  if (!plan || plan.used <= plan.planned) return false;
  if (paceStatus !== "tight" && paceStatus !== "running_hot") return false;
  return lastWarned !== localDay(now);
}
