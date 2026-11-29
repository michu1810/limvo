import { useEffect, useState } from "react";
import { bridge } from "../bridge";
import type { LocalUsage } from "../core/localUsage";
import type { ProviderReport } from "../core/snapshot";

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

  // biome-ignore lint/correctness/useExhaustiveDependencies: a new reading or opening asks again.
  useEffect(() => {
    if (!providerId) return;
    let active = true;
    bridge
      .localUsage(providerId)
      .then((usage) => {
        if (active) setAnswers((previous) => ({ ...previous, [providerId]: usage }));
      })
      .catch(() => {
        // Without an answer the flyout simply has no projects to show.
      });
    return () => {
      active = false;
    };
  }, [providerId, fetchedAt, shown]);

  return providerId ? (answers[providerId] ?? null) : null;
}
