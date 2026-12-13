import { useEffect, useRef, useState } from "react";
import { bridge, type NotifyLevels, type RefreshMode, type Settings } from "../../bridge";
import type { QuietHours, StatuslineState } from "../../bridge/types";
import type { WindowHistory } from "../../core/history";
import { historyCsv } from "../../core/historyCsv";
import { visibleReports } from "../../core/pins";
import type { ProviderReport } from "../../core/snapshot";
import { useI18n } from "../../i18n/I18nProvider";
import { Segmented, SwitchRow } from "../controls";
import { BackIcon, ChevronIcon } from "../icons";
import { AccountsPanel } from "./AccountsPanel";
import { TaskbarPins } from "./TaskbarPins";

const MINUTES: Record<Exclude<RefreshMode, "adaptive">, number> = { "2m": 2, "5m": 5, "15m": 15 };
/** The quiet hours offered when the switch is first turned on: the night. */
const DEFAULT_QUIET: QuietHours = { start: 22, end: 7 };
const EMPTY: readonly string[] = [];

export function SettingsPanel({
  settings,
  reports,
  histories,
  onBack,
  onLanguage,
  onStatusline,
}: {
  settings: Settings | null;
  reports: readonly ProviderReport[];
  /** The readings kept on this computer, for the export. */
  histories: Readonly<Record<string, WindowHistory>>;
  onBack: () => void;
  onLanguage: () => void;
  /** Called after the Claude Code status line was turned on, to save its first line. */
  onStatusline: () => void;
}) {
  const { t, locale, format } = useI18n();
  const [launchAtLogin, setLaunchAtLogin] = useState<boolean | null>(null);
  const [shortcutKeys, setShortcutKeys] = useState<string | null>(null);
  // The Store build has neither an update switch (the Store delivers updates)
  // nor a launch-at-login switch (it starts with Windows by default, and the
  // user turns that off in Windows' Startup apps). Unknown until the host says.
  const [store, setStore] = useState<boolean | null>(null);
  const [statusline, setStatusline] = useState<StatuslineState | null>(null);
  const [exported, setExported] = useState<"done" | "failed" | null>(null);

  useEffect(() => {
    bridge.getLaunchAtLogin().then(setLaunchAtLogin);
    bridge.hostInfo().then((host) => setStore(host.store));
    bridge.statuslineState().then(setStatusline);
  }, []);

  // The host registers the shortcut when the setting changes; ask which one took.
  // biome-ignore lint/correctness/useExhaustiveDependencies: re-read whenever the switch moves.
  useEffect(() => {
    bridge.shortcutLabel().then(setShortcutKeys);
  }, [settings?.shortcut]);
  const shortcutOn = settings?.shortcut ?? true;

  const update = (patch: Partial<Settings>) => bridge.updateSettings(patch);
  const minutes = (count: number) =>
    new Intl.NumberFormat(locale.code, {
      style: "unit",
      unit: "minute",
      unitDisplay: "short",
    }).format(count);
  const refreshOptions = [
    { value: "adaptive" as const, label: t("refreshAdaptive") },
    ...(Object.entries(MINUTES) as [RefreshMode, number][]).map(([value, count]) => ({
      value,
      label: minutes(count),
    })),
  ];
  const refresh = settings?.refresh ?? "adaptive";
  // "80 · 95%": the numbers alone, with the locale's percent sign on the last.
  const levels = (values: readonly number[]) =>
    values
      .map((value, index) =>
        index === values.length - 1 ? format.percent(value) : format.number(value),
      )
      .join(" · ");
  const clock = new Intl.DateTimeFormat(locale.code, { hour: "2-digit", minute: "2-digit" });
  const hourLabel = (hour: number) => clock.format(new Date(2000, 0, 1, hour));
  const quiet = settings?.quietHours ?? null;
  const muted = settings?.mutedServices ?? EMPTY;
  // One switch per service, named as its main account's tab; extra accounts follow it.
  const services = [
    ...new Map(
      visibleReports(reports).map((report) => [
        report.serviceId,
        reports.find((candidate) => candidate.providerId === report.serviceId)?.providerName ??
          report.providerName,
      ]),
    ),
  ];
  const exportHistory = async () => {
    const accounts = reports.map(({ providerId, providerName }) => ({
      providerId,
      name: providerName,
    }));
    try {
      const saved = await bridge.exportHistory(
        historyCsv(histories, accounts),
        t("exportHistoryTitle"),
      );
      setExported(saved ? "done" : null);
    } catch {
      setExported("failed");
    }
  };
  const levelOptions: { value: NotifyLevels; label: string }[] = [
    { value: "early", label: levels([50, 75, 90]) },
    { value: "standard", label: levels([80, 95]) },
    { value: "reached", label: t("notifyLevelsReached") },
  ];

  return (
    <>
      <header className="flyout__header">
        <button type="button" className="icon-button" aria-label={t("back")} onClick={onBack}>
          <BackIcon />
        </button>
        <h1 className="flyout__title">{t("settings")}</h1>
        {/* The running version, in view without scrolling, to compare with an update. */}
        <span className="flyout__updated" dir="ltr">
          Limvo {__APP_VERSION__}
        </span>
      </header>

      <div className="settings">
        <button type="button" className="setting" onClick={onLanguage}>
          <span className="setting__text">
            <span className="setting__label">{t("language")}</span>
            <span className="setting__hint">
              {settings?.locale ? locale.nativeName : t("systemLanguage")}
            </span>
          </span>
          <ChevronIcon />
        </button>

        {store === false && (
          <SwitchRow
            label={t("launchAtLogin")}
            checked={launchAtLogin ?? false}
            disabled={launchAtLogin === null}
            onChange={async (enabled) => setLaunchAtLogin(await bridge.setLaunchAtLogin(enabled))}
          />
        )}
        <SwitchRow
          label={t("showStrip")}
          checked={settings?.showStrip ?? true}
          onChange={(showStrip) => update({ showStrip })}
        />
        {(settings?.showStrip ?? true) && (
          <SwitchRow
            label={t("stripAllMonitors")}
            hint={t("stripAllMonitorsHint")}
            checked={settings?.stripAllMonitors ?? true}
            onChange={(stripAllMonitors) => update({ stripAllMonitors })}
          />
        )}
        {(settings?.showStrip ?? true) && <TaskbarPins reports={reports} settings={settings} />}
        <AccountsPanel settings={settings} />
        <SwitchRow
          label={t("antigravitySwitch")}
          hint={t("antigravityHint")}
          checked={settings?.allowAntigravity ?? false}
          onChange={(allowAntigravity) => update({ allowAntigravity })}
        />
        <SwitchRow
          label={t("desktopCard")}
          checked={settings?.desktopCard ?? false}
          onChange={(desktopCard) => update({ desktopCard })}
        />
        {statusline !== null && statusline !== "unavailable" && (
          <SwitchRow
            label={t("statuslineSwitch")}
            hint={
              statusline === "other"
                ? t("statuslineOther")
                : statusline === "unreadable"
                  ? t("statuslineUnreadable")
                  : statusline === "unsafe_path"
                    ? t("statuslineUnsafe")
                    : t("statuslineHint")
            }
            checked={statusline === "on"}
            disabled={
              statusline === "other" || statusline === "unreadable" || statusline === "unsafe_path"
            }
            onChange={async (enabled) => {
              try {
                const state = await bridge.setStatusline(enabled);
                setStatusline(state);
                if (state === "on") onStatusline();
              } catch {
                // The file could not be written; show what it says now.
                setStatusline(await bridge.statuslineState().catch(() => null));
              }
            }}
          />
        )}
        <SwitchRow
          label={t("notifications")}
          hint={t("notificationsHint")}
          checked={settings?.notifications ?? true}
          onChange={(notifications) => update({ notifications })}
        />
        {(settings?.notifications ?? true) && (
          <>
            <div className="setting setting--stacked">
              <span className="setting__text">
                <span className="setting__label">{t("notifyLevels")}</span>
              </span>
              <Segmented
                label={t("notifyLevels")}
                value={settings?.notifyLevels ?? "standard"}
                options={levelOptions}
                onChange={(notifyLevels) => update({ notifyLevels })}
              />
            </div>
            <SwitchRow
              label={t("notifyForecast")}
              hint={t("notifyForecastHint")}
              checked={settings?.notifyForecast ?? true}
              onChange={(notifyForecast) => update({ notifyForecast })}
            />
            <SwitchRow
              label={t("notifySession")}
              hint={t("notifySessionHint")}
              checked={settings?.notifySession ?? true}
              onChange={(notifySession) => update({ notifySession })}
            />
            <SwitchRow
              label={t("notifySummary")}
              hint={t("notifySummaryHint")}
              checked={settings?.notifySummary ?? true}
              onChange={(notifySummary) => update({ notifySummary })}
            />
            <SwitchRow
              label={t("quietHours")}
              hint={
                quiet
                  ? t("quietHoursHint", {
                      start: hourLabel(quiet.start),
                      end: hourLabel(quiet.end),
                    })
                  : undefined
              }
              checked={quiet !== null}
              onChange={(enabled) => update({ quietHours: enabled ? DEFAULT_QUIET : null })}
            />
            {quiet && (
              <div className="setting setting--hours">
                {(["start", "end"] as const).map((edge) => {
                  const label = t(edge === "start" ? "quietHoursFrom" : "quietHoursTo");
                  const other = quiet[edge === "start" ? "end" : "start"];
                  // The same hour twice would mean never, so a step skips the other edge.
                  const stepped = (delta: 1 | -1) => {
                    const hour = (quiet[edge] + delta + 24) % 24;
                    return hour === other ? (hour + delta + 24) % 24 : hour;
                  };
                  return (
                    // Buttons rather than a native list, whose popup would take
                    // the focus and hide the flyout like any click elsewhere.
                    <fieldset key={edge} className="hour-pick">
                      <legend className="setting__hint">{label}</legend>
                      <span className="hour-step">
                        {([-1, 1] as const).map((delta) => (
                          <button
                            key={delta}
                            type="button"
                            className="hour-step__button"
                            style={{ order: delta === -1 ? 0 : 2 }}
                            aria-label={`${label} ${hourLabel(stepped(delta))}`}
                            onClick={() =>
                              update({ quietHours: { ...quiet, [edge]: stepped(delta) } })
                            }
                          >
                            {delta === -1 ? "\u2212" : "+"}
                          </button>
                        ))}
                        <span className="hour-step__value" style={{ order: 1 }} aria-live="polite">
                          {hourLabel(quiet[edge])}
                        </span>
                      </span>
                    </fieldset>
                  );
                })}
              </div>
            )}
            {services.length > 1 && <ServiceNotifications services={services} muted={muted} />}
          </>
        )}
        <SwitchRow
          label={t("shortcut")}
          hint={
            !shortcutOn
              ? undefined
              : shortcutKeys
                ? t("shortcutHint", { keys: shortcutKeys })
                : t("shortcutTaken")
          }
          checked={shortcutOn}
          onChange={(shortcut) => update({ shortcut })}
        />
        <SwitchRow
          label={t("showApiCost")}
          hint={t("showApiCostHint")}
          checked={settings?.showApiCost ?? false}
          onChange={(showApiCost) => update({ showApiCost })}
        />
        <SwitchRow
          label={t("shareStatus")}
          hint={t("shareStatusHint")}
          checked={settings?.shareStatus ?? false}
          onChange={(shareStatus) => update({ shareStatus })}
        />
        <button type="button" className="setting" onClick={exportHistory}>
          <span className="setting__text">
            <span className="setting__label">{t("exportHistory")}</span>
            <span className="setting__hint" aria-live="polite">
              {exported === "done"
                ? t("exportHistoryDone")
                : exported === "failed"
                  ? t("exportHistoryFailed")
                  : t("exportHistoryHint")}
            </span>
          </span>
          <ChevronIcon />
        </button>
        <SwitchRow
          label={t("planColors")}
          hint={t("planColorsHint")}
          checked={settings?.planColors ?? true}
          onChange={(planColors) => update({ planColors })}
        />
        {store === false && (
          <SwitchRow
            label={t("checkUpdates")}
            hint={t("checkUpdatesHint")}
            checked={settings?.checkUpdates ?? true}
            onChange={(checkUpdates) => update({ checkUpdates })}
          />
        )}

        <div className="setting setting--stacked">
          <span className="setting__text">
            <span className="setting__label">{t("refreshFrequency")}</span>
            <span className="setting__hint">
              {refresh === "adaptive"
                ? t("refreshAdaptiveHint")
                : t("refreshEvery", { interval: minutes(MINUTES[refresh] ?? 5) })}
            </span>
          </span>
          <Segmented
            label={t("refreshFrequency")}
            value={refresh}
            options={refreshOptions}
            onChange={(value) => update({ refresh: value })}
          />
        </div>
      </div>
    </>
  );
}

/**
 * One switch per signed-in service for its notifications. Two quick clicks
 * build on each other, not on settings the host has yet to answer with.
 */
function ServiceNotifications({
  services,
  muted,
}: {
  services: readonly (readonly [string, string])[];
  muted: readonly string[];
}) {
  const { t } = useI18n();
  const sending = useRef<string[] | null>(null);
  const toggle = (serviceId: string, enabled: boolean) => {
    const base = sending.current ?? [...muted];
    const next = enabled ? base.filter((id) => id !== serviceId) : [...base, serviceId];
    sending.current = next;
    bridge.updateSettings({ mutedServices: next }).finally(() => {
      if (sending.current === next) sending.current = null;
    });
  };
  return (
    <section className="settings__group" aria-label={t("notifyServices")}>
      <div className="setting setting--heading">
        <span className="setting__text">
          <span className="setting__label">{t("notifyServices")}</span>
        </span>
      </div>
      <div className="pins">
        {services.map(([serviceId, name]) => (
          <SwitchRow
            key={serviceId}
            label={name}
            checked={!muted.includes(serviceId)}
            onChange={(enabled) => toggle(serviceId, enabled)}
          />
        ))}
      </div>
    </section>
  );
}
