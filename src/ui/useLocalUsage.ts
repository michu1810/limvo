import { useEffect, useState } from "react";
import { bridge } from "../bridge";
import type { LocalUsage } from "../core/localUsage";
import type { ProviderReport } from "../core/snapshot";
import type { TopProject } from "../core/summary";

const TOP_KEY = "limvo.topProjects.v1";

/**
 * The projects and hours the core read from the session files of the
 * report's account. Asked again whenever the flyout opens and whenever a new
 * reading arrives; the core answers from its index and only reads what the
 * tools appended since. Kept per account, so switching tabs shows the last
 * answer at once instead of an empty space.
 */
export function useLocalUsage(
  report: ProviderReport | undefined,
  shown: number,
): LocalUsage | null {
  const [answers, setAnswers] = useState<Record<string, LocalUsage | null>>({});
  const providerId = report?.providerId;
  const fetchedAt = report?.snapshot?.fetchedAt;
  // Before the first reading the core counts a default week, not the
  // period; such an answer must not replace the project of the real one.
  const counted = report?.state === "ok" && Boolean(report.snapshot?.headline?.resetsAt);

  // biome-ignore lint/correctness/useExhaustiveDependencies: a new reading or opening asks again.
  useEffect(() => {
    if (!providerId) return;
    let active = true;
    bridge
      .localUsage(providerId)
      .then((usage) => {
        if (usage && counted) rememberTopProject(providerId, usage);
        if (active) setAnswers((previous) => ({ ...previous, [providerId]: usage }));
      })
      .catch(() => {
        // Without an answer the flyout simply has no projects to show.
      });
    return () => {
      active = false;
    };
  }, [providerId, fetchedAt, shown, counted]);

  return providerId ? (answers[providerId] ?? null) : null;
}

/**
 * The project each account's work last went into most, for the summary of
 * its period once that period has reset and the core only answers about the
 * next one. Only the folder's name is kept, as the flyout shows it. Known
 * for the accounts whose tab the flyout showed during the period, since only
 * the shown tab asks the core.
 */
export function loadTopProjects(): Record<string, TopProject> {
  try {
    const parsed: unknown = JSON.parse(localStorage.getItem(TOP_KEY) ?? "{}");
    return parsed && typeof parsed === "object" ? (parsed as Record<string, TopProject>) : {};
  } catch {
    return {};
  }
}

function rememberTopProject(providerId: string, usage: LocalUsage) {
  const top = usage.projects[0];
  const known = loadTopProjects();
  const next: TopProject = { since: usage.since, name: top?.name ?? "" };
  const before = known[providerId];
  if (before?.since === next.since && before.name === next.name) return;
  try {
    localStorage.setItem(TOP_KEY, JSON.stringify({ ...known, [providerId]: next }));
  } catch {
    // Storage can be unavailable; the summary then names no project.
  }
}
