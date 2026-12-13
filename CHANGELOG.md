# Changelog

All notable changes to Limvo are listed here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.7.1] - 2026-12-13

### Changed

- Google Antigravity is off until you turn it on in _Settings > Google
  Antigravity_. Google's Antigravity terms forbid using its sign-in in other
  apps and may suspend your Antigravity access, so Limvo no longer reads it
  unless you accept that risk. If you used it in 0.7.0, turn it on again.
- Codex is asked under Limvo's own name instead of as `codex-cli`.

### Fixed

- The amount at API prices sits at the end of its row, like every other value.

### Security

- Logs show folders in your user profile as `%USERPROFILE%` and accounts by
  their id, so a log attached to an issue carries neither your Windows user
  name nor the names you gave accounts.
- A service that answers with a redirect is refused instead of followed, and
  requests go over HTTPS only, so no header reaches another host.
- A network path (`\\server\share`) found in a session file is never opened,
  so a crafted log line cannot make Windows contact another computer.

## [0.7.0] - 2026-12-13

### Added

- Session reset: a notification when a five-hour session that got to 80%
  or more is over, so you know you can get back to work. Claude stops
  reporting a session once it lapses, so Limvo goes by its reset time and
  reads again right after it.
- Period summary: the notification that a week or month reset now says how
  it went, with its peak, the average peak of the periods before and, for
  an account whose tab you opened during the period, the project most of
  its Claude Code or Codex work went into. With the
  summary on, every period that saw any use is summed up, not only the busy
  ones.
- Quiet hours: no notifications between two hours you choose, past midnight
  if you like, and a switch per service to keep one service quiet.
- What the past periods say about the plan, as a plain count under them:
  how many of the last weeks or months reached the limit, or stayed under
  half of it.
- API cost estimate: an opt-in row under the projects with what the period's
  Claude Code work would cost at the API's list prices, and each project's
  part of it in its tooltip.
- Share with other apps: an opt-in `status.json` next to the settings with
  every service's limits, and `limvo.exe --status`, which prints it as JSON
  for scripts and widgets and exits with 1 when Limvo is not running.
- Export history: the readings kept on this computer as a CSV file, saved
  where you choose.

### Changed

- On a plan whose main limit is the five-hour session, its reset is now
  announced by _Session reset_ (on time, even when the service stops
  reporting the session) instead of as a main limit, and follows that switch.
- The tray icon is always the Limvo mark, its meter showing the main limit.
  With Claude's logo in the package it used to show that logo instead, which
  looked like Claude's own app and stopped following the readings.

### Security

- Updated `serde_json` to 1.0.157 (RUSTSEC-2026-0649, RUSTSEC-2026-0650,
  RUSTSEC-2026-0659), and `serde` to 1.0.230 and `pin-project-lite` to
  0.2.19, whose earlier versions were yanked.

## [0.6.1] - 2026-11-29

### Fixed

- Limvo 0.6.0 closed right after it started, when its panel asked for the
  projects before the app had finished starting. It starts as before.

## [0.6.0] - 2026-11-29

### Added

- Projects this week: under the split by product, which projects your
  Claude Code or Codex work went into this period, from the session files
  those tools keep on this computer, weighted by model. Only token counts,
  models, times and folder names are read; the conversations are skipped.
- Hours and models: a map of when you work over the last two weeks, by
  weekday and hour, and every project of the period with the models it ran
  on.
- Today's share: for a weekly or monthly limit, how much you used since
  midnight against an even share of what was left when the day started,
  with one notification a day when it is used up while the pace is tight.
- The previous period's curve behind the chart, with where it stood at the
  same point.
- Claude Code's status line: a switch in the settings puts the limit, the
  pace, today's share and the reset under the prompt of Claude Code. A
  status line of your own is never replaced.

### Changed

- A period with many readings is thinned out instead of losing its start,
  so the chart always spans the whole period.

### Security

- Updated `url` to 2.5.9 (RUSTSEC-2026-0592) and `cookie` to 0.18.3
  (RUSTSEC-2026-0594), both used inside Tauri.
- Pull requests, pushes to `develop` and `main`, and releases now check the
  Rust crates and npm packages against the published security advisories,
  and a release does not start while that check fails.

## [0.5.2] - 2026-11-12

### Changed

- The Microsoft Store version starts with Windows by default and lists itself
  in Windows' Startup apps, where it can be turned off. Its settings no
  longer show _Launch at login_. An install that had it off is turned on
  once with this update.
- Task Manager names Limvo's windows by what they are, in the app's
  language: "Limvo · taskbar reading" and "Limvo · desktop card" instead
  of "Limvo strip" and "Limvo card", also on their WebView2 processes.

### Fixed

- A switch in the settings, such as a limit in the taskbar, shows its new
  state as soon as it is saved, instead of waiting for the change to come
  back from the app and sometimes staying as it was.

## [0.5.1] - 2026-11-11

### Fixed

- The Microsoft Store version gets this release, and with it everything
  that is new in 0.5.0: the Widgets board card, GitHub Copilot, the budget
  to the reset and the pace warning. 0.5.0 reached only the installer.

## [0.5.0] - 2026-11-11

### Added

- A card on the Windows 11 Widgets board (Store version): the main limit of
  every signed-in service with its pace and reset, in small, medium and
  large. A click opens the flyout; the larger sizes can refresh.
- GitHub Copilot, the fifth service, with its official mark: premium
  requests on paid plans, or chat and completions on Copilot Free, for the
  month to the reset, with the plan badge and a colour of its own. Limvo reads the GitHub CLI's sign-in,
  so `gh auth login` once is all it takes.
- A budget to the reset: when a limit is _Tight_ or _Running hot_, the
  flyout says how much a day you can use to make it to the reset, next to
  your rate so far, for example "To last until Tue ~13.9% a day · now
  ~16.7%". On the last day, and for a five-hour session, it counts per hour.
- An early warning: once per period, a notification says when the main limit
  runs out at the current pace and what daily budget would make it last. It
  waits for the first tenth of the period, so one busy hour after a reset
  says nothing, and stays quiet once the first level has been announced.
  _Settings > Pace warning_ turns it off.
- _Settings > Notify at_ chooses when a main limit is announced: at 50, 75
  and 90%, at 80 and 95% as before, or only when it is reached.
- Past weeks (past months for Cursor): the peak of each of the last eight
  periods beside the running one, with their average, so a glance says
  whether the plan fits. It fills in as periods finish while Limvo runs.
- The tray icon's tooltip adds the daily budget to a limit that could run
  out, as long as every pinned limit still fits.
- With extra accounts, a hot or spent account points to another account of
  the same service that lasts to its reset, for example "More room on
  Claude · Work, 46% until Sun". A click opens its tab.

### Fixed

- With several limits in the taskbar, the reading no longer stays as wide as
  the first service that reported and cuts the others off.

## [0.4.1] - 2026-11-10

### Fixed

- In Hebrew and other right-to-left languages, the large percentage showed
  its digits in reverse (51% read as 15%), and a plan badge such as Max 20×
  put its sign first.

## [0.4.0] - 2026-11-10

### Added

- A Microsoft Store package. Installed from the Store, Limvo gets its
  updates from the Store, so _Check for updates_ is not shown, and _Launch
  at login_ uses the Windows startup apps list. Settings are shared with the
  installer version.

### Changed

- Once code signing is turned on, the app inside the installer is signed as
  well as the installer itself.

## [0.3.1] - 2026-11-04

### Fixed

- "No connection" no longer shows when a service only asked Limvo to slow
  down. The last reading stays on screen, and Limvo waits at least two
  minutes, longer after each refusal. Activity, an opened flyout or Refresh
  no longer cut that wait short, which used to keep Claude refusing for
  hours.

## [0.3.0] - 2026-11-04

### Added

- Extra accounts: up to four more Claude Code or Codex accounts, each signed
  in from its own folder, added in _Settings > Extra accounts_. Each gets its
  own tab and taskbar limits, with a letter beside the service's mark to tell
  them apart. An extra Claude account reads only its folder, never the
  desktop app.

### Changed

- The running version shows in the settings header, without scrolling, and
  in the tray icon's tooltip.

## [0.2.0] - 2026-11-04

### Added

- In-app updates: Limvo checks GitHub Releases twice a day and offers a newer
  version in the flyout. It installs only when you choose _Update_ and only if
  the update is signed with the release key. _Settings > Check for updates_
  turns the check off. _Later_ hides a version for three days; a newer one
  shows at once.

### Fixed

- The taskbar reading no longer disappears after you open the hidden tray
  icons or click the taskbar: it comes back on top of the taskbar at once,
  below the tray overflow and menus.
- The taskbar reading no longer blinks off during Alt+Tab, Task View and
  window previews.
- A minimised taskbar reading (for example after Win+D) returns within a
  moment instead of up to half a second later.

## [0.1.1] - 2026-11-04

### Fixed

- The Claude plan is read from the account profile, so an upgrade shows at
  once with the plan's own name (for example Ultra) instead of the plan the
  sign-in had when it was created.

## [0.1.0] - 2026-11-04

### Added

- Four services: Claude, Codex (ChatGPT plans), Cursor and Google Antigravity,
  each with its logo, plan badge and colour, in tabs in the flyout.
- Cursor's monthly included usage, split into Auto and API.
- Antigravity's weekly quota per agent model.
- Taskbar pins: choose up to six limits across services; several limits sit
  side by side in the taskbar.
- Notifications, the week chart and the tray tooltip cover every service.
- A taskbar reading on every monitor, with the flyout opening above the one
  that was clicked.
- Long views scroll inside the flyout, which never grows past the screen.
- Taskbar reading next to the notification area, following the taskbar theme.
- Flyout with the weekly limit, time to reset, pace and projection, the split
  by product and model-specific caps.
- Adaptive refresh that follows activity in each service's tools, plus fixed
  schedules.
- Windows notifications at 80%, 95%, when a limit is reached and when a busy
  week resets.
- Desktop card that stays below other windows and remembers its position.
- Settings: language, start with Windows, taskbar reading, desktop card,
  notifications, update frequency.
- Sign-in from the Claude desktop app (classic and Microsoft Store) and the
  Claude Code CLI.
- Eleven languages, including right-to-left Hebrew.
- Rolling drum counter for the percentage, with odometer-style carries.
- Plan badge (Free, Pro, Max 5×, Max 20×, Team, Enterprise), styled per plan.
- Tray icon whose meter fills with usage, or the provider's own mark when it is bundled.
- Plan colours: the accent follows the account's plan.
- Week chart against an even pace, and a forecast of when the limit runs out.
- Extra usage (paid credits) among the other limits.
- System-wide shortcut, Win+Shift+H with Ctrl+Alt+H as the fallback.
- App icon, and a branded per-user installer with a language selector and
  installer texts translated into all eleven languages.
