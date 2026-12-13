import type { UsageWindow } from "./snapshot";

/**
 * The five-hour session of one account, remembered between readings, to say
 * when a session that got close to its limit is over and the allowance is
 * back.
 *
 * A reset cannot be told from the readings alone: Claude stops reporting the
 * session once it has lapsed, instead of reporting it at 0%. So the reset is
 * told by the clock: a session is over once its reset time has passed,
 * whatever the next reading holds.
 */
export interface SessionMemory {
  /** When the remembered session resets. */
  resetsAt: string;
  /** The most it reached. */
  peak: number;
}

/**
 * A session that reached this far is worth a notification when it resets:
 * the same mark as a busy main limit, which a session is on a plan without
 * a weekly limit.
 */
export const SESSION_RESET_WORTH = 80;
/**
 * A reset older than this is not announced: after the computer slept through
 * it, "your session has reset" hours later would only be noise.
 */
export const SESSION_RESET_RECENT_MS = 30 * 60_000;
/** A reset time that moves by less than this is the service adjusting it, not a new session. */
const SAME_SESSION_MS = 3600_000;

/**
 * Compares the session in a fresh reading (or `null` when the service
 * reports none) with the remembered one. Returns whether to announce the
 * reset, and the memory to keep, `null` when there is no session to watch.
 */
export function evaluateSession(
  session: Pick<UsageWindow, "percent" | "resetsAt"> | null,
  memory: SessionMemory | null,
  now: Date,
): { announce: boolean; memory: SessionMemory | null } {
  // A session whose reset has passed is over, whatever a late or repeated
  // reading says; remembering it again would announce its end twice.
  const current =
    session?.resetsAt && Date.parse(session.resetsAt) > now.getTime()
      ? { resetsAt: session.resetsAt, peak: session.percent }
      : null;
  if (!memory) return { announce: false, memory: current };

  const endsAt = Date.parse(memory.resetsAt);
  if (!Number.isFinite(endsAt)) return { announce: false, memory: current };
  if (now.getTime() >= endsAt) {
    // The service moved the reset a little, even after it passed: the same
    // session, still running. Its end is announced at the new time, once.
    if (current && Date.parse(current.resetsAt) - endsAt < SAME_SESSION_MS) {
      return {
        announce: false,
        memory: { resetsAt: current.resetsAt, peak: Math.max(memory.peak, current.peak) },
      };
    }
    const announce =
      memory.peak >= SESSION_RESET_WORTH && now.getTime() - endsAt <= SESSION_RESET_RECENT_MS;
    // Only a session reset at least an hour later is the next one.
    return { announce, memory: current };
  }

  // The session is still running. Without a reading of it, keep what is known.
  if (!current) return { announce: false, memory };
  const moved = Math.abs(Date.parse(current.resetsAt) - endsAt);
  return {
    announce: false,
    memory:
      moved < SAME_SESSION_MS
        ? { resetsAt: current.resetsAt, peak: Math.max(memory.peak, current.peak) }
        : current,
  };
}

/** The session among a reading's limits: the headline when the plan has no weekly one. */
export function sessionWindow(
  headline: UsageWindow | null,
  windows: readonly UsageWindow[],
): UsageWindow | null {
  return [headline, ...windows].find((window) => window?.kind === "session") ?? null;
}

/**
 * When to read again so a session worth announcing is announced as it
 * resets, rather than at the next scheduled reading: the earliest such reset
 * still ahead, or `null`.
 */
export function nextSessionCheck(
  memories: Readonly<Record<string, SessionMemory | null>>,
  now: Date,
): number | null {
  let earliest: number | null = null;
  for (const memory of Object.values(memories)) {
    if (!memory || memory.peak < SESSION_RESET_WORTH) continue;
    const at = Date.parse(memory.resetsAt);
    if (at > now.getTime() && (earliest === null || at < earliest)) earliest = at;
  }
  return earliest;
}
