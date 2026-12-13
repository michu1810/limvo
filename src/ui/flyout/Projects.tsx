import type { LocalUsage, ProjectShare } from "../../core/localUsage";
import { projectRows } from "../../core/localUsage";
import type { UsageWindow } from "../../core/snapshot";
import { useI18n } from "../../i18n/I18nProvider";
import type { MessageKey } from "../../i18n/resolve";
import { useAnimatedNumber } from "../hooks";
import { ChevronIcon } from "../icons";
import { Meter } from "../Meter";

export const TITLE: Record<UsageWindow["kind"], MessageKey> = {
  weekly: "projectsWeekly",
  scoped: "projectsWeekly",
  monthly: "projectsMonthly",
  session: "projectsPeriod",
};

export const TOOL: Record<LocalUsage["source"], string> = {
  claude_code: "Claude Code",
  codex: "Codex",
};

/**
 * Which projects the work of this period went into, from the session files
 * of the account's coding tool on this computer. Hidden until there is work
 * to split, so a service without such files keeps its flyout as it was.
 */
export function Projects({
  usage,
  window,
  replay,
  showCost,
  onDetails,
}: {
  usage: LocalUsage | null;
  window: UsageWindow;
  replay: number;
  /** Show what the work would have cost through the API, where its prices are known. */
  showCost: boolean;
  /** Opens the hours and every project with its models. */
  onDetails: () => void;
}) {
  const { t, format } = useI18n();
  if (!usage || usage.projects.length === 0) return null;

  const tool = TOOL[usage.source];
  const title = t(TITLE[window.kind]);
  const { rows, rest } = projectRows(usage.projects);
  const cost = showCost ? usage.apiCostUsd : null;

  return (
    <section className="group projects" aria-label={title}>
      <div className="group__head">
        <h2 className="group__title">{title}</h2>
        <span className="group__aside" title={t("projectsHint", { tool })}>
          {t("projectsSource", { tool })}
        </span>
      </div>
      <ul className="group__rows">
        {rows.map((project) => (
          <ProjectRow
            key={project.name}
            project={project}
            replay={replay}
            cost={cost === null ? null : (cost * project.share) / 100}
          />
        ))}
        {rest && (
          <ShareRow
            label={t("projectsRest", { count: format.number(rest.count) })}
            share={rest.share}
            replay={replay}
            muted
          />
        )}
        {cost !== null && cost > 0 && (
          <li className="limit limit--total" title={t("apiCostHint", { tool })}>
            <span className="limit__label">{t("apiCost")}</span>
            <span className="limit__value">{t("apiCostValue", { amount: format.usd(cost) })}</span>
          </li>
        )}
        <li>
          <button type="button" className="limit limit--link" onClick={onDetails}>
            <span className="limit__label">{t("activityOpen")}</span>
            <ChevronIcon />
          </button>
        </li>
      </ul>
    </section>
  );
}

function ProjectRow({
  project,
  replay,
  cost,
}: {
  project: ProjectShare;
  replay: number;
  /** The project's part of the API cost, when it is shown. */
  cost: number | null;
}) {
  const { t, format } = useI18n();
  const models = project.models
    .map((model) => `${model.name} ${format.percent(Math.max(1, Math.round(model.share)))}`)
    .join(" · ");
  const detail =
    cost === null ? models : `${models} · ${t("apiCostValue", { amount: format.usd(cost) })}`;
  return (
    <ShareRow
      label={project.name || t("projectUnknown")}
      share={project.share}
      replay={replay}
      detail={detail}
    />
  );
}

function ShareRow({
  label,
  share,
  replay,
  detail,
  muted = false,
}: {
  label: string;
  share: number;
  replay: number;
  detail?: string | undefined;
  muted?: boolean;
}) {
  const { t, format } = useI18n();
  const counted = useAnimatedNumber(share, replay, 750);
  const value =
    share < 1
      ? t("shareUnderOne", { percent: format.percent(1) })
      : format.percent(Math.round(counted));
  return (
    <li className="limit" data-muted={muted || undefined} title={detail}>
      <span className="limit__label" dir="auto">
        {label}
      </span>
      <Meter size="small" value={share} label={label} replay={replay} />
      <span className="limit__value">{value}</span>
    </li>
  );
}
