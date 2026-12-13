import type { ProviderReport } from "../core/snapshot";
import { SCENARIOS, type ScenarioName, scenarioLocalUsage, scenarioReports } from "./scenarios";
import type { Bridge, Settings, StatuslineState } from "./types";

/**
 * Development host for `npm run dev` in a plain browser. Query parameters:
 * `scenario` (see `SCENARIOS`), `codex=off`, `more` (adds Cursor and
 * Antigravity), `pins`, `locale` (for example `he`) and
 * `now` (an ISO instant, for reproducible screenshots), `update` (a
 * version to offer, for example `0.2.0`), `accounts` (adds a second
 * Claude account, "Praca"), `local=off` (no session files on this
 * computer, so no projects or hours) and `statusline` (`other` for a
 * status line of the user's own, `none` without Claude Code). Refresh cycles
 * through a small change so motion can be checked without the app.
 */
export function createBrowserBridge(): Bridge {
  const params = new URLSearchParams(window.location.search);
  const requested = params.get("scenario") ?? "reference";
  const name: ScenarioName = requested in SCENARIOS ? (requested as ScenarioName) : "reference";
  const withCodex = params.get("codex") !== "off";
  const fixedNow = params.get("now");
  const now = () => (fixedNow ? new Date(fixedNow) : new Date());
  const withMore = params.has("more");
  const withAccount = params.has("accounts");
  const withCopilot = params.has("copilot");
  const build = () => scenarioReports(name, now(), withCodex, withMore, withAccount, withCopilot);

  let reports: ProviderReport[] = build();
  let settings: Settings = {
    locale: params.get("locale"),
    showStrip: true,
    stripAllMonitors: true,
    notifications: true,
    notifyLevels: "standard",
    notifyForecast: true,
    notifySession: true,
    notifySummary: true,
    quietHours: null,
    mutedServices: [],
    showApiCost: params.has("cost"),
    shareStatus: false,
    // The scenarios show Antigravity, as a user who turned it on sees it.
    allowAntigravity: true,
    refresh: "adaptive",
    desktopCard: false,
    shortcut: true,
    planColors: true,
    pinned: params.get("pins")?.split(",") ?? null,
    checkUpdates: true,
    accounts: withAccount
      ? [{ id: "claude~2", service: "claude", folder: "D:\\claude-praca", label: "Praca" }]
      : [],
  };
  const offered = params.get("update");
  const update = offered ? { version: offered, currentVersion: __APP_VERSION__ } : null;
  let launchAtLogin = true;
  // `statusline=other` shows a status line of the user's own; `statusline=none` no Claude Code.
  const statusline = params.get("statusline");
  let statuslineState: StatuslineState =
    statusline === "other" ? "other" : statusline === "none" ? "unavailable" : "off";
  let refreshes = 0;
  const reportListeners = new Set<(reports: ProviderReport[]) => void>();
  const settingsListeners = new Set<(settings: Settings) => void>();
  const shownListeners = new Set<() => void>();

  const subscribe = <T>(listeners: Set<(value: T) => void>, listener: (value: T) => void) => {
    listeners.add(listener);
    return Promise.resolve(() => {
      listeners.delete(listener);
    });
  };

  // A browser tab is "shown" once, after it loads and React has subscribed.
  window.addEventListener("load", () => {
    window.setTimeout(() => {
      for (const listener of shownListeners) listener();
    }, 60);
  });

  return {
    getReports: () => Promise.resolve(reports),
    onReports: (listener) => subscribe(reportListeners, listener),
    async refresh() {
      refreshes += 1;
      const next = build();
      for (const report of next) {
        const headline = report.snapshot?.headline;
        if (headline) headline.percent = Math.min(100, headline.percent + (refreshes % 3) * 4);
        if (report.snapshot) report.snapshot.fetchedAt = now().toISOString();
      }
      reports = next;
      for (const listener of reportListeners) listener(reports);
    },

    getSettings: () => Promise.resolve(settings),
    onSettings: (listener) => subscribe(settingsListeners, listener),
    async updateSettings(patch) {
      settings = { ...settings, ...patch };
      for (const listener of settingsListeners) listener(settings);
      return settings;
    },
    getLaunchAtLogin: () => Promise.resolve(launchAtLogin),
    shortcutLabel: () => Promise.resolve(settings.shortcut ? "Win+Shift+H" : null),
    async setLaunchAtLogin(enabled) {
      launchAtLogin = enabled;
      return enabled;
    },

    systemLocales: () => Promise.resolve(navigator.languages),
    hostInfo: () =>
      Promise.resolve({
        material: "none",
        taskbarTheme: matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light",
        store: new URLSearchParams(window.location.search).has("store"),
      }),
    onTaskbarTheme: () => Promise.resolve(() => {}),
    localizeTray: () => Promise.resolve(),
    updateWidget: () => Promise.resolve(),
    async nameWindow(title) {
      document.title = title;
    },
    async notify(toast) {
      console.info("[notification]", toast.title, toast.body);
    },
    onFlyoutShown: (listener) => {
      shownListeners.add(listener);
      return Promise.resolve(() => {
        shownListeners.delete(listener);
      });
    },

    async addAccount(service, label) {
      // The browser has no folder dialog; pretend one was picked.
      const id = `${service}~${settings.accounts.length + 2}`;
      const folder = `D:\\${service}-${settings.accounts.length + 2}`;
      settings = {
        ...settings,
        accounts: [...settings.accounts, { id, service, folder, label: label.trim() || id }],
      };
      for (const listener of settingsListeners) listener(settings);
      return settings;
    },
    async removeAccount(id) {
      settings = { ...settings, accounts: settings.accounts.filter((a) => a.id !== id) };
      for (const listener of settingsListeners) listener(settings);
      return settings;
    },
    async renameAccount(id, label) {
      settings = {
        ...settings,
        accounts: settings.accounts.map((a) => (a.id === id ? { ...a, label } : a)),
      };
      for (const listener of settingsListeners) listener(settings);
      return settings;
    },

    getUpdate: () => Promise.resolve(update),
    onUpdate: () => Promise.resolve(() => {}),
    async installUpdate() {
      console.info("[update] would install", update?.version);
    },

    localUsage: (providerId) =>
      Promise.resolve(
        params.get("local") === "off"
          ? null
          : scenarioLocalUsage(
              reports.find((report) => report.providerId === providerId),
              now(),
            ),
      ),

    async exportHistory(csv) {
      // The browser has no save dialog; download the file instead.
      const link = document.createElement("a");
      link.href = URL.createObjectURL(new Blob([csv], { type: "text/csv" }));
      link.download = "limvo-history.csv";
      link.click();
      URL.revokeObjectURL(link.href);
      return true;
    },

    statuslineState: () => Promise.resolve(statuslineState),
    async setStatusline(enabled) {
      if (statuslineState === "on" || statuslineState === "off")
        statuslineState = enabled ? "on" : "off";
      return statuslineState;
    },
    async publishStatusline(lines, paused) {
      if (statuslineState === "on") console.info("[status line]", lines, paused);
    },

    async openUsagePage(providerId) {
      const url = reports.find((report) => report.providerId === providerId)?.snapshot
        ?.usagePageUrl;
      if (url) window.open(url, "_blank", "noopener");
    },
    fitFlyout: () => Promise.resolve(),
    fitStrip: () => Promise.resolve(),
    toggleFlyout: () => Promise.resolve(),
    hideFlyout: () => Promise.resolve(),
    dragCard: () => Promise.resolve(),
    quit: () => Promise.resolve(),
  };
}
