/**
 * The work the coding tools on this computer logged, as the core reads it
 * from their session files: how it splits between projects over the current
 * period, and the hours of the last two weeks. Mirrors `LocalUsage` in
 * `src-tauri/src/local_usage/mod.rs`.
 *
 * Shares are of the user's own activity on this computer, weighted by model
 * and token type. They are not shares of the plan limit: chats in a browser
 * or on another device leave no file here.
 */
export interface LocalUsage {
  source: "claude_code" | "codex";
  /** RFC 3339 start of the period the projects are counted over. */
  since: string;
  /** Largest first. */
  projects: ProjectShare[];
  /** Quarter hours with any work since `hoursSince`, oldest first. */
  hours: HourShare[];
  hoursSince: string;
  /**
   * The period's work at API list prices, in US dollars: Claude Code only,
   * `null` for Codex. An estimate, shown only when the user turns it on.
   */
  apiCostUsd: number | null;
}

export interface ProjectShare {
  /** The project folder's name; empty when the tool recorded none. */
  name: string;
  /** Share of the period's work, 0 to 100. */
  share: number;
  /** Largest first; shares of the project's work, 0 to 100. */
  models: ModelShare[];
}

export interface ModelShare {
  name: string;
  share: number;
}

export interface HourShare {
  /** Unix milliseconds of the start of the quarter hour. */
  at: number;
  /** Share of the work of the whole span, 0 to 100. */
  share: number;
}

export interface ProjectRows {
  rows: ProjectShare[];
  /** The projects folded into one row, or `null` when every project has its own. */
  rest: { count: number; share: number } | null;
}

/** Below this share a project only adds a row of noise. */
const MIN_SHARE = 1;

/**
 * The projects worth a row: the largest `limit`, then the rest folded into
 * one. Folding a single project would take a row to save none, so it keeps
 * its own; projects under a percent are folded whatever the count.
 */
export function projectRows(projects: readonly ProjectShare[], limit = 4): ProjectRows {
  const visible = projects.filter((project) => project.share >= MIN_SHARE);
  const fits = visible.length <= limit + 1 && visible.length === projects.length;
  const rows = fits ? [...projects] : visible.slice(0, limit);
  const folded = projects.length - rows.length;
  if (folded === 0) return { rows, rest: null };
  const shown = rows.reduce((sum, project) => sum + project.share, 0);
  return { rows, rest: { count: folded, share: Math.max(0, 100 - shown) } };
}

/** The work of the last two weeks by weekday and hour, in local time. */
export interface HourGrid {
  /** Seven rows from the locale's first day of the week, of 24 hours each: shares of all the work. */
  rows: number[][];
  /** The largest cell, which the colours are scaled to. */
  max: number;
  /** The busiest hour, as the weekday (0 for Sunday) and the hour, or `null` without work. */
  peak: { weekday: number; hour: number } | null;
}

/**
 * Lays the hours out on a week. `firstDay` is the weekday the rows start on,
 * 0 for Sunday and 1 for Monday, as `Date.getDay` counts.
 */
export function hourGrid(hours: readonly HourShare[], firstDay: number): HourGrid {
  const rows = Array.from({ length: 7 }, () => Array<number>(24).fill(0));
  for (const hour of hours) {
    const at = new Date(hour.at);
    const row = rows[(at.getDay() - firstDay + 7) % 7];
    if (row) row[at.getHours()] = (row[at.getHours()] ?? 0) + hour.share;
  }
  let max = 0;
  let peak: HourGrid["peak"] = null;
  rows.forEach((row, index) => {
    row.forEach((share, clock) => {
      if (share > max) {
        max = share;
        peak = { weekday: (index + firstDay) % 7, hour: clock };
      }
    });
  });
  return { rows, max, peak };
}
