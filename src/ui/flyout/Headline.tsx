import type { CSSProperties } from "react";
import type { WindowHistory } from "../../core/history";
import { budgetWorthShowing, computePace, limitReachedAt } from "../../core/pace";
import type { PlanBadge, UsageWindow } from "../../core/snapshot";
import { type DayPlan, dayPlan } from "../../core/today";
import { useI18n } from "../../i18n/I18nProvider";
import type { MessageKey } from "../../i18n/resolve";
import { headlineLabel, PACE_MESSAGE } from "../labels";
import { Meter } from "../Meter";
import { RollingPercent } from "../RollingNumber";
import { WeekChart } from "./WeekChart";

/** The pace sentence names the period the window runs over. */
const PACE_DETAIL: Record<UsageWindow["kind"], MessageKey> = {
  session: "paceDetailSession",
  weekly: "paceDetailWeekly",
  monthly: "paceDetailMonthly",
  scoped: "paceDetailWeekly",
};

export function Headline({
  window,
  now,
  replay = 0,
  compact = false,
  plan = null,
  history,
}: {
  /** Earlier readings of this period, for the weekly chart. */
  history?: WindowHistory | undefined;
  window: UsageWindow;
  /** The account's plan, shown as a badge beside the label. */
  plan?: PlanBadge | null;
  now: Date;
  /** Changing it counts the number up again, as when the flyout opens. */
  replay?: number;
  /** The desktop card drops the pace detail to stay small. */
  compact?: boolean;
}) {
  const i18n = useI18n();
  const { t, format } = i18n;
  const pace = computePace(window, now);
  const runsOutAt = limitReachedAt(window, now);
  const budget = budgetWorthShowing(window, now);
  const today = compact ? null : dayPlan(window, history, now);
  const resetsAt = window.resetsAt ? new Date(window.resetsAt) : null;
  const remaining = resetsAt ? resetsAt.getTime() - now.getTime() : null;
  const label = headlineLabel(window, i18n);

  return (
    <section className="headline" data-compact={compact || undefined} aria-label={label}>
      <div className="headline__label">
        <p className="eyebrow">{label}</p>
        {plan && (
          // `auto`: a Latin plan name such as "Max 20×" keeps its order in a right-to-left layout.
          <span className="plan" data-plan={plan.id} dir="auto">
            {plan.label}
          </span>
        )}
      </div>
      <div className="headline__row">
        <RollingPercent className="headline__value" value={window.percent} replay={replay} />
        {resetsAt && remaining !== null && (
          <p className="headline__reset">
            <strong>
              {remaining > 60_000
                ? t("resetsIn", { duration: format.duration(remaining) })
                : t("resetsSoon")}
            </strong>
            <time dateTime={resetsAt.toISOString()}>{format.weekdayTime(resetsAt)}</time>
          </p>
        )}
      </div>

      <Meter
        size="large"
        value={window.percent}
        marker={pace?.elapsed ?? null}
        severity={window.severity}
        label={label}
        replay={replay}
      />

      {pace && (
        <p className="pace">
          {/* Keyed on the status so a change plays the pill's arrival again. */}
          <span key={pace.status} className="pill" data-status={pace.status}>
            {t(PACE_MESSAGE[pace.status])}
          </span>
          {!compact && (
            <span className="pace__detail">
              {t(PACE_DETAIL[window.kind], {
                elapsed: format.percent(pace.elapsed * 100),
                projected: format.percent(pace.projected),
              })}
            </span>
          )}
        </p>
      )}

      {!compact && pace && (
        <WeekChart
          window={window}
          history={history}
          now={now}
          projected={pace.projected}
          replay={replay}
        />
      )}
      {!compact && runsOutAt && (
        <p className="forecast" role="status">
          {t("forecastLimitAt", { when: format.weekdayTime(runsOutAt) })}
        </p>
      )}
      {today && <Today plan={today} />}
      {!compact && budget && resetsAt && (
        <p className="budget" data-hot={pace?.status === "running_hot" || undefined}>
          <span className="budget__label">
            {t("budgetUntil", {
              // On the last day the weekday alone would not say how much time is left.
              day: budget.unit === "day" ? format.weekday(resetsAt) : format.weekdayTime(resetsAt),
            })}
          </span>
          <span className="budget__rates">
            <strong className="budget__allowed">
              {t(budget.unit === "day" ? "budgetPerDay" : "budgetPerHour", {
                rate: format.percentTenths(budget.allowed),
              })}
            </strong>
            <span className="budget__now">
              {t("budgetNow", { rate: format.percentTenths(budget.current) })}
            </span>
          </span>
        </p>
      )}
    </section>
  );
}

/**
 * Today's use against an even share of what was left at midnight. The bar
 * fills up to the share and turns to the warning colour past it.
 */
function Today({ plan }: { plan: DayPlan }) {
  const { t, format } = useI18n();
  const over = plan.used > plan.planned;
  const filled = plan.planned > 0 ? Math.min(1, plan.used / plan.planned) : 1;
  return (
    <p className="today" data-over={over || undefined} title={t("todayHint")}>
      <span className="today__label">{t("todayLabel")}</span>
      <span className="today__track" aria-hidden="true">
        <span className="today__fill" style={{ "--today": filled } as CSSProperties} />
      </span>
      <span className="today__value">
        {t("todayOf", {
          used: format.percentTenths(plan.used),
          planned: format.percentTenths(plan.planned),
        })}
      </span>
    </p>
  );
}
