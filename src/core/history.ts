/**
 * Readings of one window over its current period, for the weekly chart, the
 * curve of the period before it, and the peak of each period before that,
 * for the history of past periods.
 *
 * When the reset time moves on, the running period's readings become the
 * previous period (thinned out) and its peak a past entry, and the history
 * starts over. Readings that repeat the previous value are folded together
 * unless enough time has passed, so a quiet day does not fill the store.
 */

export interface Reading {
  /** Unix milliseconds. */
  at: number;
  percent: number;
}

/** A finished period: when it reset and the most it reached while Limvo watched. */
export interface PastPeriod {
  resetsAt: string;
  peak: number;
}

export interface WindowHistory {
  resetsAt: string;
  readings: Reading[];
  /** Finished periods, oldest first. Missing until one has finished. */
  past?: PastPeriod[];
  /** The readings of the period just finished, for its curve on the chart. Missing until one has finished. */
  previous?: PreviousPeriod;
}

/** The period before the running one: when it reset and how it went. */
export interface PreviousPeriod {
  resetsAt: string;
  readings: Reading[];
}

/** Repeat a flat value at most this often, so the chart still shows idle stretches. */
const FLAT_SPACING_MS = 30 * 60_000;
/**
 * A week of five-minute readings fits with room to spare. A service whose
 * share moves by fractions can say more; the store is then thinned out
 * instead of losing the start of the period.
 */
const MAX_READINGS = 600;
/** Enough to draw the previous period's curve across the chart. */
const MAX_PREVIOUS = 160;
/** Past periods kept: two months of weeks. */
export const MAX_PAST = 8;
/**
 * A reset time that moves on by less than this is the service adjusting it,
 * not a new period, and leaves no past entry behind.
 */
const NEW_PERIOD_MS = 3600_000;

export function addReading(
  history: WindowHistory | undefined,
  resetsAt: string,
  reading: Reading,
): WindowHistory {
  const current =
    history && history.resetsAt === resetsAt
      ? history
      : { resetsAt, readings: [], ...finishedAfter(history, resetsAt, reading.at) };
  const last = current.readings.at(-1);

  if (last && reading.at <= last.at) return current;
  if (last && last.percent === reading.percent && reading.at - last.at < FLAT_SPACING_MS) {
    return current;
  }
  const readings = thin([...current.readings, reading], MAX_READINGS);
  return { ...current, resetsAt, readings };
}

/**
 * At most `max` readings, keeping the first, the last and the most recent
 * quarter as they are and dropping every other one before that, so the
 * readings still span the whole period.
 */
export function thin(readings: readonly Reading[], max: number): Reading[] {
  let kept = [...readings];
  while (kept.length > max) {
    const recent = Math.max(1, Math.floor(max / 4));
    const older = kept.slice(0, kept.length - recent);
    const halved = older.filter((_, index) => index === 0 || index % 2 === 0);
    if (halved.length === older.length) break;
    kept = [...halved, ...kept.slice(kept.length - recent)];
  }
  return kept.length > max ? kept.slice(-max) : kept;
}

/**
 * The past periods and the previous one once `history` gives way to the
 * period ending at `resetsAt`. The old period counts only if it has ended by
 * `now`: a service whose headline can switch to another quota mid-period
 * (Antigravity leads with its fullest model) would otherwise leave a period
 * behind that never finished.
 */
function finishedAfter(
  history: WindowHistory | undefined,
  resetsAt: string,
  now: number,
): Pick<WindowHistory, "past" | "previous"> {
  if (!history) return {};
  const past = history.past ?? [];
  const oldReset = Date.parse(history.resetsAt);
  const moved = Date.parse(resetsAt) - oldReset;
  const ended = now >= oldReset - NEW_PERIOD_MS;
  if (!(moved >= NEW_PERIOD_MS) || !ended || history.readings.length === 0) {
    return {
      ...(past.length > 0 ? { past } : {}),
      ...(history.previous ? { previous: history.previous } : {}),
    };
  }
  const peak = Math.max(...history.readings.map((reading) => reading.percent));
  return {
    past: [...past, { resetsAt: history.resetsAt, peak }].slice(-MAX_PAST),
    previous: { resetsAt: history.resetsAt, readings: thin(history.readings, MAX_PREVIOUS) },
  };
}

export interface ChartPoint {
  /** Share of the period, 0 to 1. */
  x: number;
  /** Usage, 0 to 100. */
  y: number;
}

/**
 * Points for the chart: the period starts empty, then every reading, then
 * the reading the user is looking at now.
 */
export function chartPoints(
  history: WindowHistory | undefined,
  resetsAt: string,
  periodSeconds: number,
  current: Reading,
): ChartPoint[] {
  const end = Date.parse(resetsAt);
  const start = end - periodSeconds * 1000;
  const span = end - start;
  if (!Number.isFinite(span) || span <= 0) return [];

  const toPoint = (reading: Reading): ChartPoint => ({
    x: Math.min(1, Math.max(0, (reading.at - start) / span)),
    y: Math.min(100, Math.max(0, reading.percent)),
  });
  const kept =
    history && history.resetsAt === resetsAt
      ? history.readings.filter((reading) => reading.at >= start && reading.at < current.at)
      : [];
  return [{ x: 0, y: 0 }, ...kept.map(toPoint), toPoint(current)];
}

/**
 * The previous period's curve on the running period's chart, from its own
 * start to its reset, or `null` when there is none or it is not the period
 * just before: after weeks away from the computer, last month's week says
 * little about this one.
 */
export function previousPoints(
  history: WindowHistory | undefined,
  resetsAt: string,
  periodSeconds: number,
): ChartPoint[] | null {
  const previous = history?.resetsAt === resetsAt ? history.previous : undefined;
  if (!previous || previous.readings.length === 0) return null;
  const period = periodSeconds * 1000;
  const end = Date.parse(previous.resetsAt);
  const gap = Date.parse(resetsAt) - end;
  if (!Number.isFinite(gap) || gap < period / 2 || gap > period * 1.5) return null;
  const start = end - period;
  const toPoint = (reading: Reading): ChartPoint => ({
    x: Math.min(1, Math.max(0, (reading.at - start) / period)),
    y: Math.min(100, Math.max(0, reading.percent)),
  });
  const points = previous.readings.filter((reading) => reading.at >= start).map(toPoint);
  return points.length > 0 ? [{ x: 0, y: 0 }, ...points] : null;
}

/**
 * Where the previous period stood at the same point of its course as `x`,
 * between the readings around it. `null` past its last reading, which would
 * only repeat that reading as if nothing happened after.
 */
export function previousAt(points: readonly ChartPoint[], x: number): number | null {
  const after = points.findIndex((point) => point.x >= x);
  if (after === -1) return null;
  const right = points[after];
  const left = points[after - 1];
  if (!right) return null;
  if (!left || right.x === left.x) return right.y;
  return left.y + ((right.y - left.y) * (x - left.x)) / (right.x - left.x);
}
