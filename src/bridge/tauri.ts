import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import {
  isPermissionGranted,
  requestPermission,
  sendNotification,
} from "@tauri-apps/plugin-notification";
import type { LocalUsage } from "../core/localUsage";
import type { ProviderReport } from "../core/snapshot";
import type { AvailableUpdate, Bridge, HostInfo, Settings, StatuslineState, Theme } from "./types";

/** Event names shared with `src-tauri/src/events.rs`. */
const REPORT_EVENT = "report-updated";
const SETTINGS_EVENT = "settings-updated";
const TASKBAR_THEME_EVENT = "taskbar-theme";
const FLYOUT_SHOWN_EVENT = "flyout-shown";
const UPDATE_EVENT = "update-available";

/**
 * Windows of this page that follow the settings. The host broadcasts every
 * change, but the window that made one also hands on the saved settings the
 * host answers with, so its own switches never wait on the broadcast.
 */
const settingsListeners = new Set<(settings: Settings) => void>();

export const tauriBridge: Bridge = {
  getReports: () => invoke<ProviderReport[]>("get_reports"),
  onReports: (listener) =>
    listen<ProviderReport[]>(REPORT_EVENT, (event) => listener(event.payload)),
  refresh: () => invoke("refresh"),

  getSettings: () => invoke<Settings>("get_settings"),
  async onSettings(listener) {
    const stop = await listen<Settings>(SETTINGS_EVENT, (event) => listener(event.payload));
    settingsListeners.add(listener);
    return () => {
      settingsListeners.delete(listener);
      stop();
    };
  },
  async updateSettings(patch) {
    const saved = await invoke<Settings>("update_settings", { patch });
    for (const listener of settingsListeners) listener(saved);
    return saved;
  },
  getLaunchAtLogin: () => invoke<boolean>("get_launch_at_login"),
  setLaunchAtLogin: (enabled) => invoke<boolean>("set_launch_at_login", { enabled }),
  shortcutLabel: () => invoke<string | null>("shortcut_label"),

  systemLocales: () => invoke<string[]>("system_locales"),
  hostInfo: () => invoke<HostInfo>("host_info"),
  onTaskbarTheme: (listener) =>
    listen<Theme>(TASKBAR_THEME_EVENT, (event) => listener(event.payload)),
  localizeTray: (texts) => invoke("localize_tray", { ...texts }),
  updateWidget: (card) => invoke("update_widget", { card }),
  async nameWindow(title) {
    document.title = title;
    await getCurrentWindow().setTitle(title);
  },
  async notify(toast) {
    const granted = (await isPermissionGranted()) || (await requestPermission()) === "granted";
    if (granted) sendNotification(toast);
  },
  onFlyoutShown: (listener) => listen(FLYOUT_SHOWN_EVENT, () => listener()),

  addAccount: (service, label, title) => invoke<Settings>("add_account", { service, label, title }),
  removeAccount: (id) => invoke<Settings>("remove_account", { id }),
  renameAccount: (id, label) => invoke<Settings>("rename_account", { id, label }),

  getUpdate: () => invoke<AvailableUpdate | null>("get_update"),
  onUpdate: (listener) => listen<AvailableUpdate>(UPDATE_EVENT, (event) => listener(event.payload)),
  installUpdate: () => invoke("install_update"),

  localUsage: (providerId) => invoke<LocalUsage | null>("local_usage", { providerId }),
  statuslineState: () => invoke<StatuslineState>("statusline_state"),
  setStatusline: (enabled) => invoke<StatuslineState>("set_statusline", { enabled }),
  publishStatusline: (lines, paused) => invoke("publish_statusline", { lines, paused }),
  exportHistory: (csv, title) => invoke<boolean>("export_history", { csv, title }),
  openUsagePage: (providerId) => invoke("open_usage_page", { providerId }),
  fitFlyout: (height) => invoke("fit_flyout", { height }),
  fitStrip: (width) => invoke("fit_strip", { width }),
  toggleFlyout: () => invoke("toggle_flyout"),
  hideFlyout: () => invoke("hide_flyout"),
  dragCard: () => getCurrentWindow().startDragging(),
  quit: () => invoke("quit"),
};
