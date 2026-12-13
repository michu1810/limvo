import type { PastPeriod } from "./history";

/**
 * The project the most work went into, kept from the last answer about the
 * running period: once the period resets, the core only answers about the
 * new one, so the summary of the old one needs what was seen before.
 */
export interface TopProject {
  /** RFC 3339 start of the period the answer counted. */
  since: string;
  name: string;
}

/** How a finished period went, for the notification that it reset. */
export interface PeriodSummary {
  peak: number;
  /** The average peak of the periods before it, when there are at least two. */
  average: number | null;
  /** Where the most work went, when it is known for this very period. */
  project: string | null;
}

/** Two periods make an average worth comparing with. */
const MIN_AVERAGED = 2;
/** The answer's start and the period's start may differ by the service adjusting the reset. */
const SAME_START_MS = 3600_000;

/**
 * Sums up the period that ended at `endedAt`, which ran for `periodSeconds`.
 * `past` may or may not hold that period already; it is left out of the
 * average either way, so the period is compared with the ones before it.
 */
export function periodSummary(
  peak: number,
  endedAt: string | null,
  periodSeconds: number | null,
  past: readonly PastPeriod[],
  top: TopProject | undefined,
): PeriodSummary {
  const before = past.filter((period) => period.resetsAt !== endedAt);
  const average =
    before.length >= MIN_AVERAGED
      ? before.reduce((sum, period) => sum + period.peak, 0) / before.length
      : null;

  let project: string | null = null;
  if (top?.name && endedAt && periodSeconds) {
    const start = Date.parse(endedAt) - periodSeconds * 1000;
    if (Math.abs(Date.parse(top.since) - start) < SAME_START_MS) project = top.name;
  }
  return { peak, average, project };
}
