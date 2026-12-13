import type { PastPeriod } from "./history";

/**
 * What the peaks of the finished periods say about the plan, told as a
 * plain count, never as advice: they only cover periods Limvo watched, and
 * a weekly peak says nothing about the five-hour sessions within it.
 */
export type PlanFit =
  /** The limit was reached in `count` of the last `total` periods. */
  | { kind: "short"; count: number; total: number }
  /** The peak stayed under `under` percent in `count` of the last `total` periods. */
  | { kind: "roomy"; under: number; count: number; total: number };

/** Fewer periods than this say too little to count. */
export const PLAN_FIT_MIN_PERIODS = 4;
/** A peak this high counts as reaching the limit, which services report as 99 or 100. */
const REACHED = 99;
/** A peak under this leaves half the plan unused. */
const ROOMY_UNDER = 50;

export function planFit(past: readonly PastPeriod[]): PlanFit | null {
  const total = past.length;
  if (total < PLAN_FIT_MIN_PERIODS) return null;
  const reached = past.filter((period) => period.peak >= REACHED).length;
  // Half of the periods cut short: the plan is regularly too small.
  if (reached * 2 >= total) return { kind: "short", count: reached, total };
  const roomy = past.filter((period) => period.peak < ROOMY_UNDER).length;
  // Three quarters of them at half or less, and none cut short.
  if (reached === 0 && roomy * 4 >= total * 3)
    return { kind: "roomy", under: ROOMY_UNDER, count: roomy, total };
  return null;
}
