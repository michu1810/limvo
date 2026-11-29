import type { CSSProperties } from "react";
import { hourGrid, type LocalUsage } from "../../core/localUsage";
import type { UsageWindow } from "../../core/snapshot";
import { useI18n } from "../../i18n/I18nProvider";
import { BackIcon } from "../icons";
import { Meter } from "../Meter";
import { TITLE as PROJECTS_TITLE, TOOL } from "./Projects";

/**
 * The work the account's coding tool logged on this computer, in full: at
 * which hours of the week it happens, and every project of the period with
 * the models it ran on.
 */
export function ActivityPanel({
  usage,
  window,
  onBack,
}: {
  usage: LocalUsage;
  window: UsageWindow | null;
  onBack: () => void;
}) {
  const { t } = useI18n();
  const tool = TOOL[usage.source];

  return (
    <>
      <header className="flyout__header">
        <button type="button" className="icon-button" aria-label={t("back")} onClick={onBack}>
          <BackIcon />
        </button>
        <h1 className="flyout__title">{t("activityTitle", { tool })}</h1>
      </header>
      <HourMap usage={usage} />
      {usage.projects.length > 0 && (
        <section className="group" aria-label={t(PROJECTS_TITLE[window?.kind ?? "weekly"])}>
          <h2 className="group__title">{t(PROJECTS_TITLE[window?.kind ?? "weekly"])}</h2>
          <ul className="group__rows">
            {usage.projects.map((project) => (
              <ProjectDetail
                key={project.name}
                name={project.name || t("projectUnknown")}
                share={project.share}
                models={project.models}
              />
            ))}
          </ul>
        </section>
      )}
      <p className="activity__note">{t("projectsHint", { tool })}</p>
    </>
  );
}

function ProjectDetail({
  name,
  share,
  models,
}: {
  name: string;
  share: number;
  models: LocalUsage["projects"][number]["models"];
}) {
  const { t, format } = useI18n();
  const percent = (value: number) =>
    value < 1 ? t("shareUnderOne", { percent: format.percent(1) }) : format.percent(value);
  return (
    <li className="limit limit--detail">
      <span className="limit__label" dir="auto">
        {name}
      </span>
      <Meter size="small" value={share} label={name} />
      <span className="limit__value">{percent(share)}</span>
      {models.length > 0 && (
        <span className="limit__models">
          {models.map((model) => `${model.name} ${percent(model.share)}`).join(" · ")}
        </span>
      )}
    </li>
  );
}

/** The locale's first day of the week, as `Date.getDay` counts; Monday where it cannot be told. */
function firstDayOfWeek(code: string): number {
  try {
    const locale = new Intl.Locale(code) as Intl.Locale & {
      getWeekInfo?: () => { firstDay: number };
      weekInfo?: { firstDay: number };
    };
    const firstDay = locale.getWeekInfo?.().firstDay ?? locale.weekInfo?.firstDay ?? 1;
    return firstDay % 7;
  } catch {
    return 1;
  }
}

/** Hours of the day labelled under the map. */
const MARKED_HOURS = [0, 6, 12, 18];

/**
 * Seven rows of 24 hours, each cell as strong as its share of the busiest
 * one. Time reads left to right in every language, like the chart.
 */
function HourMap({ usage }: { usage: LocalUsage }) {
  const { t, locale, format } = useI18n();
  const firstDay = firstDayOfWeek(locale.code);
  const grid = hourGrid(usage.hours, firstDay);
  // Any week will do for naming weekdays: 4 January 2026 was a Sunday.
  const dayName = (weekday: number, style: "short" | "long") =>
    new Intl.DateTimeFormat(locale.code, { weekday: style }).format(new Date(2026, 0, 4 + weekday));
  const clock = (hour: number) =>
    new Intl.DateTimeFormat(locale.code, { hour: "numeric" }).format(new Date(2026, 0, 4, hour));
  const span = (weekday: number, hour: number) =>
    `${dayName(weekday, "long")} ${clock(hour)}-${clock((hour + 1) % 24)}`;
  const share = (value: number) =>
    value < 1 ? t("shareUnderOne", { percent: format.percent(1) }) : format.percent(value);

  return (
    <section className="group activity" aria-label={t("activityHours")}>
      <div className="group__head">
        <h2 className="group__title">{t("activityHours")}</h2>
        <span className="group__aside">{t("activityHoursSpan")}</span>
      </div>
      {grid.max === 0 ? (
        <p className="activity__empty">{t("activityEmpty")}</p>
      ) : (
        <>
          <div className="hours" role="img" aria-label={t("activityHours")}>
            {grid.rows.map((row, index) => {
              const weekday = (index + firstDay) % 7;
              return (
                <div key={weekday} className="hours__row">
                  <span className="hours__day">{dayName(weekday, "short")}</span>
                  {row.map((part, hour) => (
                    <span
                      // biome-ignore lint/suspicious/noArrayIndexKey: the hour is the cell.
                      key={hour}
                      className="hours__cell"
                      data-empty={part === 0 || undefined}
                      title={part > 0 ? `${span(weekday, hour)}: ${share(part)}` : undefined}
                      style={{ "--heat": part / grid.max } as CSSProperties}
                    />
                  ))}
                </div>
              );
            })}
            <div className="hours__row hours__row--clock" aria-hidden="true">
              <span className="hours__day" />
              {MARKED_HOURS.map((hour) => (
                <span
                  key={hour}
                  className="hours__clock"
                  style={{ gridColumn: `${hour + 2} / span 6` }}
                >
                  {clock(hour)}
                </span>
              ))}
            </div>
          </div>
          {grid.peak && (
            <p className="activity__peak">
              {t("activityPeak", { when: span(grid.peak.weekday, grid.peak.hour) })}
            </p>
          )}
        </>
      )}
    </section>
  );
}
