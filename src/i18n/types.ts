/**
 * Every string the UI shows. Placeholders in `{braces}` are filled by `fill()`.
 * Numbers, dates and durations are not part of these strings: they are
 * formatted with `Intl` for the active locale, so translators never handle them.
 */
export interface Messages {
  /** Window title, for example "Claude Usage". Placeholder: `{provider}`. */
  usageTitle: string;
  /** Placeholder `{time}` is a relative time such as "3 min ago". */
  updated: string;
  updatedJustNow: string;

  headlineWeekly: string;
  headlineSession: string;
  headlineMonthly: string;
  /** Placeholder `{duration}`, for example "1 day 16 hr". */
  resetsIn: string;
  resetsSoon: string;

  paceOnTrack: string;
  paceTight: string;
  paceHot: string;
  paceReached: string;
  /** Placeholders `{elapsed}` and `{projected}` are formatted percentages. */
  paceDetailWeekly: string;
  paceDetailSession: string;
  paceDetailMonthly: string;

  byProductWeekly: string;
  otherLimits: string;
  windowSession: string;
  windowWeekly: string;
  /** Placeholder `{name}` is the model name, for example "Fable". */
  windowScoped: string;
  windowMonthly: string;
  windowMonthlyNamed: string;

  openUsagePage: string;
  refresh: string;
  quit: string;
  language: string;
  systemLanguage: string;
  back: string;

  /** Taskbar label. Placeholders `{percent}` and `{day}`, for example "51% until Tue". */
  stripUntil: string;

  stateLoading: string;
  /** Placeholder `{time}` is a relative time. */
  stateOffline: string;
  /** Placeholder `{provider}`. */
  stateAuthRequired: string;
  /** Placeholder `{provider}`. */
  stateNoCredentials: string;
  stateError: string;
  /** The service asked to slow down before a first reading. Placeholder `{provider}`. */
  stateRateLimited: string;
  retry: string;

  settings: string;
  launchAtLogin: string;
  showStrip: string;
  stripAllMonitors: string;
  stripAllMonitorsHint: string;
  desktopCard: string;
  notifications: string;
  notificationsHint: string;
  /** Label of the choice of levels; the options are percentages, and this one word. */
  notifyLevels: string;
  /** The option that announces only a reached limit. */
  notifyLevelsReached: string;
  notifyForecast: string;
  notifyForecastHint: string;
  refreshFrequency: string;
  refreshAdaptive: string;
  refreshAdaptiveHint: string;
  /** Placeholder `{interval}`, for example "5 min". */
  refreshEvery: string;

  /** Placeholders `{window}` and `{percent}`. */
  notifyThresholdTitle: string;
  /** Placeholder `{when}`, a weekday and time. Also used when a limit is reached. */
  notifyThresholdBody: string;
  /** Placeholder `{window}`. */
  notifyReachedTitle: string;
  /** Placeholder `{window}`. */
  notifyResetTitle: string;
  notifyResetBody: string;
  /** The pace would empty the window before its reset. Placeholders `{window}` and `{when}`, a weekday and time. */
  notifyForecastTitle: string;
  /** Placeholders `{day}`, as in `budgetUntil`, and `{rate}`, a percentage. */
  notifyForecastBodyDay: string;
  /** Placeholders `{day}` and `{rate}`. */
  notifyForecastBodyHour: string;

  extraUsage: string;
  /** Placeholders `{used}` and `{limit}` are formatted amounts of money. */
  extraUsageOf: string;
  /** Placeholder `{when}`, a weekday and time before the reset. */
  forecastLimitAt: string;
  /** Accessible description of the weekly chart. */
  weekChart: string;
  pastWeeks: string;
  pastMonths: string;
  /** Average peak of the past periods. Placeholder `{percent}`. */
  pastAverage: string;
  /** One past period. Placeholders `{period}`, a day and month such as "Nov 4", and `{percent}`. */
  pastBar: string;
  /** Label of the running period's bar. */
  pastNow: string;
  /** Opens the budget line. Placeholder `{day}`, a weekday, or a weekday and time on the last day. */
  budgetUntil: string;
  /** Placeholder `{rate}`, a percentage that may have one decimal, for example "13.9%". */
  budgetPerDay: string;
  /** Placeholder `{rate}`. */
  budgetPerHour: string;
  /** The rate so far, beside the budget. Placeholder `{rate}`. */
  budgetNow: string;
  /** Another account of the same service that lasts. Placeholder `{name}`, for example "Claude · Work". */
  roomierAccount: string;
  /** The Widgets board card with no service signed in. */
  widgetEmpty: string;
  /** Names of the windows in Task Manager. Product name first, then what the window is. */
  windowTitleStrip: string;
  windowTitleCard: string;

  shortcut: string;
  /** Placeholder `{keys}`, for example "Win+Shift+H". */
  shortcutHint: string;
  shortcutTaken: string;
  planColors: string;
  planColorsHint: string;
  services: string;
  taskbarPins: string;
  taskbarPinsHint: string;

  checkUpdates: string;
  checkUpdatesHint: string;
  /** Placeholder `{version}`, for example "0.2.0". */
  updateAvailable: string;
  updateInstall: string;
  updateLater: string;
  updateInstalling: string;
  updateFailed: string;

  accounts: string;
  accountsHint: string;
  addAccount: string;
  accountName: string;
  chooseFolder: string;
  /** Title of the system folder dialog. Placeholder `{service}`, "Claude" or "Codex". */
  accountFolderTitle: string;
  /** Placeholder `{name}`, for example "Claude · Work". */
  removeAccount: string;
  /** Placeholder `{count}`. */
  accountErrorTooMany: string;
  accountErrorDefault: string;
  accountErrorDuplicate: string;
  /** Placeholder `{service}`. */
  accountErrorNoSignIn: string;

  /** Title of the split of this week's local work by project. */
  projectsWeekly: string;
  projectsMonthly: string;
  /** For a five-hour session. */
  projectsPeriod: string;
  /** Where the split comes from. Placeholder `{tool}`: "Claude Code" or "Codex". */
  projectsSource: string;
  /** Tooltip that explains the split. Placeholder `{tool}`. */
  projectsHint: string;
  /** The projects folded into one row. Placeholder `{count}`. */
  projectsRest: string;
  /** A project whose session recorded no folder. */
  projectUnknown: string;
  /** A share below one percent. Placeholder `{percent}` is "1%". */
  shareUnderOne: string;

  /** Switch that puts the reading in Claude Code's status line. */
  statuslineSwitch: string;
  statuslineHint: string;
  /** The user already has a status line of their own. */
  statuslineOther: string;
  /** Claude Code's settings file is not plain JSON Limvo can safely rewrite. */
  statuslineUnreadable: string;
  /** In Claude Code's status line when Limvo has no current reading. */
  statusPaused: string;
  /** Status line part. Placeholder `{when}`, for example "Mon 07:21". */
  statusRunsOut: string;
  /** Status line part. Placeholder `{when}`. */
  statusResets: string;
  /** Status line part: the five-hour session. Placeholder `{percent}`. */
  statusSession: string;

  /** Label of today's use against its share of the limit. */
  todayLabel: string;
  /** Placeholders `{used}` and `{planned}` are percentages, for example "6.2% of 5.1%". */
  todayOf: string;
  /** Tooltip that explains today's share. */
  todayHint: string;
  /** Placeholder `{window}`, the limit's name. */
  notifyTodayTitle: string;
  /** Placeholders `{used}` and `{planned}`. */
  notifyTodayBody: string;
  /** Status line part. Placeholders `{used}` and `{planned}`. */
  statusToday: string;

  /** Under the chart, beside the grey curve of the week before. Placeholder `{percent}`. */
  chartPreviousWeekly: string;
  /** The same for a monthly limit. Placeholder `{percent}`. */
  chartPreviousMonthly: string;

  /** Row at the end of the projects that opens the hours and models. */
  activityOpen: string;
  /** Title of that view. Placeholder `{tool}`: "Claude Code" or "Codex". */
  activityTitle: string;
  /** Title of the map of work by weekday and hour. */
  activityHours: string;
  /** How far back the map goes. */
  activityHoursSpan: string;
  /** The busiest hour. Placeholder `{when}`, for example "Tuesday 21-22". */
  activityPeak: string;
  /** The map without any work to show. */
  activityEmpty: string;

  /** Limvo's own folder has characters a shell could read as a command, so it will not add one. */
  statuslineUnsafe: string;

  /** Switch for the notification when a busy five-hour session resets. */
  notifySession: string;
  notifySessionHint: string;
  /** Body of that notification; its title is `notifyResetTitle`. */
  notifySessionResetBody: string;
  /** Switch for the summary in the notification that a week or month reset. */
  notifySummary: string;
  notifySummaryHint: string;
  /** Parts of that summary, joined with " · " after `notifyResetBody`. Placeholder `{percent}`. */
  summaryPeak: string;
  /** Lowercase, it follows `summaryPeak`. Placeholder `{percent}`: the peak of the periods before. */
  summaryAverage: string;
  /** Lowercase. Placeholder `{project}`: a folder name. */
  summaryProject: string;
  /** Switch for hours without notifications. */
  quietHours: string;
  /** Placeholders `{start}` and `{end}`: clock times. */
  quietHoursHint: string;
  /** Labels of the two hour pickers. */
  quietHoursFrom: string;
  quietHoursTo: string;
  /** Heading of the switches that turn each service's notifications on or off. */
  notifyServices: string;
  /** Under the past periods. Placeholders `{count}` and `{total}`, at least 4. */
  planFitShortWeeks: string;
  planFitShortMonths: string;
  /** Placeholders `{percent}`, `{count}` and `{total}`. */
  planFitRoomyWeeks: string;
  planFitRoomyMonths: string;
  /** Switch for the API cost estimate next to the projects. */
  showApiCost: string;
  showApiCostHint: string;
  /** Row label under the projects. */
  apiCost: string;
  /** The amount, marked as approximate. Placeholder `{amount}`, for example "$214". */
  apiCostValue: string;
  /** Tooltip of that row. Placeholder `{tool}`, for example "Claude Code". */
  apiCostHint: string;
  /** Switch for `status.json` and `limvo.exe --status`; the command is not translated. */
  shareStatus: string;
  shareStatusHint: string;
  /** The button that saves the history as a CSV file. */
  exportHistory: string;
  exportHistoryHint: string;
  /** Title of the save dialog. */
  exportHistoryTitle: string;
  exportHistoryDone: string;
  exportHistoryFailed: string;
  /** Switch that lets Limvo read Google Antigravity; the product name is not translated. */
  antigravitySwitch: string;
  /** Under it: Google's terms forbid its sign-in in other apps, so it is off and on at the user's own risk. */
  antigravityHint: string;
}

export interface LocaleDefinition {
  /** BCP 47 tag used for `Intl`, for example `pt-BR`. */
  code: string;
  /** Name of the language in itself, for the language menu. */
  nativeName: string;
  /** Short label on the language button, for example "PL" or "עב". */
  shortLabel: string;
  dir: "ltr" | "rtl";
  messages: Messages;
}
