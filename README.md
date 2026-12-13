<div align="center">

<img src="src-tauri/icons/128x128.png" width="72" alt="" />

# Limvo

**Your AI plan limits in the Windows taskbar: Claude, Codex, Cursor, Antigravity and GitHub Copilot, with the pace you are using them at.**

<a href="https://apps.microsoft.com/detail/9MZ7HN8V6GX5?mode=direct"><img src="https://get.microsoft.com/images/en-us%20dark.svg" width="180" alt="Get it from Microsoft" /></a>

[Download](#install) · [Features](#features) · [Services](#supported-services) · [How it works](#how-it-works) · [Setups](#setups-and-scenarios) · [Build from source](#build-from-source) · [Code signing policy](#code-signing-policy) · [Contributing](CONTRIBUTING.md)

</div>

---

Limvo puts the plan limits of the AI tools you use next to the clock. It tells
you how much of each allowance is gone, whether you are on track to make it to
the reset, and when a limit will run out at today's pace. It reads the same
numbers as each service's own usage page, refreshes them on its own while you
work, and nudges you with a Windows notification before you run out.

<p align="center">
  <img src="docs/images/flyout-dark.png" width="380" alt="The Limvo flyout in the dark theme: tabs for Claude, Codex, Cursor and Antigravity; Claude at 51% of the weekly limit, resets in 1 day 16 hr, on track with a projection of 67%" />
  <img src="docs/images/flyout-light.png" width="380" alt="The same flyout in the light theme" />
</p>

<p align="center">
  <img src="docs/images/strip-dark.png" height="48" alt="The taskbar showing four readings side by side: Claude 51%, Codex 23%, Cursor 34% and Antigravity 41%, each with its logo and a slim meter" />
  &nbsp;
  <img src="docs/images/strip-light.png" height="48" alt="A single reading in a light taskbar: 51% until Tue" />
</p>

## Features

- **Every service in one place.** Claude, Codex (ChatGPT plans), Cursor,
  Google Antigravity and GitHub Copilot each get a tab with their own logo,
  plan badge and colour. A service appears as soon as you are signed in to it on this
  computer; there is nothing to configure. Antigravity is the exception: it
  waits until you turn it on, because Google's terms forbid its sign-in in
  other apps.

  <img src="docs/images/services-dark.png" width="760" alt="Three flyouts side by side: Codex at 23% of its weekly limit with a five-hour session, Cursor at 34% of its monthly included usage running hot with a forecast, and Antigravity at 41% of the Gemini 3 Flash weekly quota with the other agent models" />

- **The taskbar shows what you choose.** One limit reads as a sentence,
  `51% until Tue`. Pin up to six limits from any services and they sit side
  by side as logo, number and meter. The reading appears on the taskbar of
  every monitor, and a click opens the flyout above the one you clicked.
- **A forecast, not just a reading.** A tick on each meter marks how much of
  the period has passed. Limvo projects your usage to the reset, labels it
  _On track_, _Tight_, _Running hot_ or _Limit reached_, charts the period
  against an even pace and says when the limit runs out at today's rate.
  When the period is tight, it also says how much a day you can use to make
  it to the reset, next to your rate so far. Below, the peaks of the last
  eight periods show whether the plan fits.

  <img src="docs/images/flyout-forecast.png" width="380" alt="Claude running hot at 78%, with the chart above the even pace, the warning that the limit runs out on Monday, the split by product and 12.40 dollars of extra usage" />

- **The whole picture per service.** Claude's weekly limit, its split between
  Claude Code, chats and Cowork, model caps and extra usage; Codex's weekly
  and five-hour windows; Cursor's monthly included usage with Auto and API;
  Antigravity's weekly quota for every agent model; Copilot's monthly
  premium requests, or chat and completions on Copilot Free.
- **Which projects use it up.** Under the split by product, the projects
  your Claude Code or Codex work went into this period, read from the
  session files those tools keep on this computer and weighted by model, so
  an hour of Fable weighs more than a day of Haiku. _Hours and models_ opens
  a map of when you work over the last two weeks and every project with the
  models it ran on. Only token counts, models, times and folder names are
  read; the conversations are skipped and nothing leaves the computer.

  <img src="docs/images/flyout-projects-dark.png" width="380" alt="The flyout with the projects of the week, shop-api 46%, limvo 27%, blog 14%, the work at API prices of about 214 dollars, and the past weeks with the note that the limit was reached in 4 of the last 6 weeks" />
- **Today's share.** For a weekly or monthly limit, how much you used since
  midnight against an even share of what was left when the day started. The
  share is fixed for the day, so it does not shrink as you work.
- **Last week beside this one.** Once a period has finished while Limvo was
  running, its curve sits behind the chart in grey, with where it stood at
  this point of the period.
- **In Claude Code's status line.** _Settings > Claude Code status line_ puts
  the limit, the pace, today's share and the reset under the prompt of
  Claude Code, for every Claude account. Limvo adds one key to Claude Code's
  `settings.json`, never replaces a status line of your own, and removes only
  its own.
- **A counter with some craft.** The percentage rolls in on drum wheels like an
  old odometer: each digit drops in from above, and a wheel only moves on when
  the one to its right passes nine.

  <img src="docs/images/counter-frames.png" width="640" alt="Four frames of the counter rolling up from 26% to 51%" />

- **Live without polling all day.** While you work in Claude Code, Codex,
  Cursor or Antigravity the readings update about once a minute; when you are
  idle they slow down to every five minutes. Fixed intervals are one click
  away.
- **Windows notifications** at 80% and 95%, when a limit is reached and when a
  busy period resets, each naming its service. Before any of those, one
  early warning when the pace would empty the main limit before the reset,
  with the daily budget that would make it last, and once a day when today's
  share is used up while the pace is tight. When a week or month resets, the
  notification sums it up: its peak, the average of the periods before and,
  if you opened that account's tab during the period, the project most of
  the work went into. When a busy five-hour session is
  over, one more says you can get back to work. Quiet hours and a switch per
  service keep them out of the way.
- **Does the plan fit?** Under the past weeks, a plain count of how many
  reached the limit, or stayed under half of it. No advice, just the count.
- **What it would cost through the API.** Turn on _API cost estimate_ and
  the projects end with what the period's Claude Code work would cost at the
  API's list prices.
- **For your own scripts.** _Share with other apps_ saves every limit as
  `status.json`, and `limvo.exe --status` prints it as JSON. _Export history_
  saves the readings kept on this computer as CSV, with commas and dot
  decimals (in Excel set to Polish or German, use _Data > From Text/CSV_).
- **A card on the Widgets board.** The Store version adds _AI plan limits_
  to the Windows 11 Widgets board (Win+W), small, medium or large, with the
  main limit of every service you are signed in to. See [docs/WIDGETS.md](docs/WIDGETS.md).
- **Plan colours.** Limvo recognises the plan (Claude Free, Pro, Max 5×,
  Max 20×, Team and Enterprise; ChatGPT, Cursor and Google AI plans) and tints
  each service in its own colour. Status colours keep their meaning.
- **Settings that respect your taskbar.** Choose the pinned limits, turn the
  reading off on other monitors, pin a compact card to the desktop, change the
  language or the update frequency.

  <img src="docs/images/settings-dark.png" width="300" alt="Settings: taskbar, the limits to pin, extra accounts, the status line, notifications with session reset, period summary, quiet hours and a switch per service, the API cost estimate, sharing with other apps and the history export" />
  <img src="docs/images/card-dark.png" width="300" alt="The desktop card in the dark theme" />

- **Keyboard shortcut.** Win+Shift+H opens the flyout from anywhere, or
  Ctrl+Alt+H when another app holds the first.
- **Native feel.** Mica material, Windows 11 motion and controls, light and
  dark themes (the strip follows the taskbar theme, the flyout follows the app
  theme), respects _Animation effects_ and high DPI.
- **Eleven languages**, including right-to-left Hebrew: English, Polski,
  Deutsch, Español, Français, Italiano, Português (Brasil), Українська, עברית,
  日本語 and 简体中文. Follows the Windows display language or your choice.

  <img src="docs/images/flyout-polish-hot.png" width="300" alt="The flyout in Polish, dark theme, running hot at 78%" />
  <img src="docs/images/flyout-hebrew.png" width="300" alt="The flyout in Hebrew, laid out right to left" />

- **Small and private.** A few megabytes, no telemetry, no account, no server
  of its own. See [Privacy and security](#privacy-and-security).

## Supported services

| Service            | Plans                                        | Limits shown                                                               | Sign-in Limvo reads                           |
| ------------------ | -------------------------------------------- | -------------------------------------------------------------------------- | --------------------------------------------- |
| **Claude**         | Free, Pro, Max 5×, Max 20×, Team, Enterprise | Weekly limit, split by product, model caps, five-hour session, extra usage | Claude desktop app, or Claude Code (`claude`) |
| **Codex**          | ChatGPT Plus, Pro, Business and others       | Weekly limit, five-hour session                                            | Codex CLI or app signed in with ChatGPT       |
| **Cursor**         | Free, Pro, Pro+, Ultra, Business             | Monthly included usage, Auto, API                                          | Cursor editor                                 |
| **Antigravity**    | Free, Google AI plans                        | Weekly quota of each agent model                                           | Google Antigravity app, once you turn it on   |
| **GitHub Copilot** | Free, Pro, Pro+, Business, Enterprise        | Premium requests, or chat and completions on Free                          | GitHub CLI (`gh auth login`)                  |

Each service is a small module behind one interface. Adding another one is
described in [CONTRIBUTING.md](CONTRIBUTING.md#add-a-service).

## Install

### Microsoft Store (recommended)

<a href="https://apps.microsoft.com/detail/9MZ7HN8V6GX5?mode=direct"><img src="https://get.microsoft.com/images/en-us%20dark.svg" width="200" alt="Get it from Microsoft" /></a>

The Store package is signed by Microsoft, so there is no SmartScreen warning,
and the Store keeps it up to date. From a terminal:

```powershell
winget install Limvo
```

### Installer from GitHub

1. Download `Limvo_<version>_x64-setup.exe` from the
   [latest release](../../releases/latest).
2. Run it. It installs for your user only, so no administrator prompt.
   Choose your language on the first screen.

<p align="center">
  <img src="docs/images/installer-welcome.png" width="420" alt="The Limvo installer welcome page with the language already matched to Windows" />
</p>

> **"Windows protected your PC"**
> The installer is not code-signed yet; free signing through SignPath
> Foundation is being set up (see the [code signing policy](#code-signing-policy)).
> Until then Microsoft SmartScreen shows this warning for new downloads.
> Choose **More info**, check that the file name matches the release, then
> **Run anyway**. You can verify the download with the SHA-256 checksum
> published next to each release, or install from the Microsoft Store instead.

### After installing

1. Limvo starts in the notification area and docks its reading in the
   taskbar. Sign in to at least one of the services (see
   [Setups](#setups-and-scenarios)).
2. Windows tucks new tray icons behind the `^` arrow. To keep the L next to the
   clock, drag it out of the overflow, or turn it on under _Settings >
   Personalization > Taskbar > Other system tray icons_.

**Updating:** the Store version updates through the Store. The installer
version checks GitHub twice a day and offers a newer version in the flyout; it
installs only when you choose _Update_ and only if it is signed with the
release key.

**One or the other:** both versions share their settings, and only one copy of
Limvo runs at a time. To switch, uninstall the one you have, then install the
other.

**Requirements:** Windows 10 version 2004 or later, or Windows 11, 64-bit. The
WebView2 runtime ships with Windows 11; on Windows 10 the installer fetches it
if it is missing.

**Uninstall:** _Settings > Apps > Installed apps > Limvo > Uninstall_. Your
preferences live in `%APPDATA%\io.github.michu1810.limvo` and can be deleted
afterwards.

## Using Limvo

| Where           | What it does                                                                                                                                                      |
| --------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Taskbar reading | Click to open or close the flyout above it. Hover to see every pinned limit by name.                                                                              |
| Tray icon       | Left click opens the flyout; right click offers _Refresh_ and _Quit_. The tooltip lists the pinned limits.                                                        |
| Flyout          | One tab per service (arrow keys switch). _Open usage page_ goes to the service's own page, _Refresh_ reads now, the sliders icon opens settings. `Esc` closes it. |
| Desktop card    | Drag it to move it; double click opens the flyout.                                                                                                                |

### Settings

| Setting                 | Default  | Notes                                                                                                                                               |
| ----------------------- | -------- | --------------------------------------------------------------------------------------------------------------------------------------------------- |
| Language                | System   | Any of the eleven languages, or follow Windows.                                                                                                     |
| Start with Windows      | Depends  | On for the Store version, managed in Windows Startup apps. Off for the installer version.                                                           |
| Show in taskbar         | On       | Turn off to keep only the tray icon.                                                                                                                |
| On every monitor        | On       | A reading on the taskbar of every display, not only the main one.                                                                                   |
| Limits in taskbar       | Main     | Each service's main limit, or up to six you pick, in the order you turn them on.                                                                    |
| Pin to desktop          | Off      | Shows the desktop card. Its position is remembered.                                                                                                 |
| Claude Code status line | Off      | Your limit, pace, today's share and reset under the prompt of Claude Code, for every Claude account. Never replaces a status line of your own.      |
| Notifications           | On       | Early warning, 80%, 95%, limit reached, and the reset after a busy period. Each once per period.                                                    |
| Notify at               | 80 · 95% | 50 · 75 · 90%, 80 · 95%, or only when the limit is reached. Applies to each main limit.                                                             |
| Pace warning            | On       | The early warning when the pace would use up the main limit before the reset, and once a day when today's share is used up while the pace is tight. |
| Session reset           | On       | When a five-hour session that got to 80% or more is over.                                                                                           |
| Period summary          | On       | The reset of every used week or month says its peak, the average before it and the top project.                                                     |
| Quiet hours             | Off      | No notifications between two hours, 22:00 to 07:00 to start with. What falls in them is not shown later.                                            |
| Notify about            | All      | One switch per service. Extra accounts follow their service.                                                                                        |
| API cost estimate       | Off      | The period's Claude Code work at API list prices, under the projects. An estimate, not what your plan costs.                                        |
| Share with other apps   | Off      | Saves the limits as `status.json` for other programs and `limvo.exe --status`. Turning it off removes the file.                                     |
| Export history          |          | Saves the readings kept on this computer as a CSV file where you choose.                                                                            |
| Keyboard shortcut       | On       | Win+Shift+H, or Ctrl+Alt+H when the first is taken. The panel shows which one is active.                                                            |
| Plan colours            | On       | Tints each service with the colour of its plan.                                                                                                     |
| Update frequency        | Adaptive | Adaptive follows activity in the services' own tools. 2, 5 or 15 minutes are fixed schedules.                                                       |
| Check for updates       | On       | Installer version only: twice a day, against GitHub Releases; installs when you choose _Update_.                                                    |
| Extra accounts          | None     | Up to four more Claude Code or Codex accounts, each signed in from its own folder.                                                                  |
| Google Antigravity      | Off      | Reads Antigravity once you turn it on. Google's terms forbid its sign-in in other apps; breaking them may suspend Antigravity access.               |

### Several accounts

A second Claude Code or Codex account lives in its own folder: sign in once
with that folder set (`CLAUDE_CONFIG_DIR` for Claude Code, `CODEX_HOME` for
Codex), then add it in _Settings > Extra accounts_. Pick the service, give it
a name such as _Work_, and choose the folder in the dialog. It gets its own
tab, its own limits in _Limits in the taskbar_, and a small letter beside the
service's mark wherever only the mark fits. When one account runs hot or
runs out and another of the same service would last to its reset, the flyout
points to it; a click opens its tab.

- An extra Claude account reads only the Claude Code sign-in in its folder,
  never the Claude desktop app, which stays with the main account.
- Removing an account only makes Limvo forget it. The folder and the sign-in
  stay as they are.
- Limvo refuses the main account's folder, a folder added twice and a folder
  with no sign-in in it.

## How it works

Limvo has no login of its own. It borrows the sign-in each service's own app
already keeps on your computer, asks the same endpoint that service uses to
draw its usage screen, and shows the answer.

| Service     | Sign-in                                                                                                                                                                             | Endpoint                                   |
| ----------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------ |
| Claude      | The Claude desktop app's `config.json`, encrypted with Windows DPAPI for your account (classic `%APPDATA%\Claude` and Microsoft Store versions), then `~/.claude/.credentials.json` | `api.anthropic.com/api/oauth/usage`        |
| Codex       | `~/.codex/auth.json`, or `%CODEX_HOME%\auth.json`                                                                                                                                   | `chatgpt.com/backend-api/wham/usage`       |
| Cursor      | The editor's settings database, `%APPDATA%\Cursor\User\globalStorage\state.vscdb`, opened read-only                                                                                 | `api2.cursor.sh` dashboard service         |
| Antigravity | The Windows Credential Manager entry the app creates, `gemini:antigravity`                                                                                                          | `cloudcode-pa.googleapis.com` model quotas |
| Copilot     | The GitHub CLI's sign-in: its Windows Credential Manager entry (`gh:github.com:`), or `oauth_token` in `%APPDATA%\GitHub CLI\hosts.yml`                                             | `api.github.com/copilot_internal/user`     |

**Under its own name.** Every request says it comes from Limvo
(`User-Agent: Limvo/<version>`), except Antigravity's quota service, which is
asked as `antigravity`, the name its own app sends. Antigravity is off until
you turn it on in the settings: Google's terms forbid using its sign-in in
other apps (see [Terms of the services](#terms-of-the-services)).

**Read only, always.** Limvo never refreshes, writes, moves or copies a
credential. A token is read when a reading is due, used for that service's
own requests and dropped. An expired
sign-in is reported as _sign in again_ instead of being renewed behind your
back, so Limvo can never sign you out of a service. Opening the service's own
app renews it.

**Adaptive updates.** None of these endpoints can push changes, so Limvo
watches the folders the services' tools write to while you use them
(`~/.claude/projects`, `~/.codex/sessions`, Cursor's workspace storage and
`~/.gemini/antigravity/conversations`, once Antigravity is on). The watch only notices that files
changed; it never opens them. A change means you are working, so the next
reading comes within a minute. Requests go out one at a time, manual refreshes closer
than ten seconds apart reuse the last answer, and rate limits from the server
are honoured. One service failing never delays or blanks another.

**Projects and hours.** For the split by project, Limvo reads the Claude
Code transcripts (`~/.claude/projects`) and Codex sessions
(`~/.codex/sessions`, compressed or not) of each account. From a response
line it keeps the token counts, the model, the time and the working folder;
the rest of the line, the conversation itself, is skipped by the parser and
never stored, logged or sent. A response counts once however many lines
repeat it, each is weighted by its model's list price per token type, and
a transcript is read on from where the last pass stopped, so after the first
pass only new lines are parsed. The result is a share of your work on this
computer, not a share of the limit: chats in a browser or on another device
leave no file here.

**Claude Code's status line.** With the switch on, Claude Code runs
`limvo.exe --statusline` after each response. That command reads the line the
app saved last, colours it and exits, without starting the app or making a
request. The Store version is started through the `limvo.exe` alias it
registers.

**For other programs.** With _Share with other apps_ on, every reading is
saved as `status.json` beside the settings: for each account its name,
state, plan id and every limit with its percentage, reset time and period
length, and no folders, tokens or error details. `limvo.exe --status` prints the same
JSON with `"running"` added, and exits with 0 while Limvo runs with fresh
readings and 1 otherwise. Limvo is a Windows app without a console, so read
its output through a pipe:

```powershell
limvo.exe --status | ConvertFrom-Json
```

The Store version keeps its files inside its package, out of other
programs' reach: use the command there.

> **These endpoints are undocumented.** Their owners can change them at any
> time. Limvo tolerates missing and new fields, keeps showing the last good
> reading when a refresh fails, and says so in the flyout, but a larger change
> on the server side may need an update of the app.

## Setups and scenarios

| Your setup                              | What happens                                                                                                                  |
| --------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------- |
| Claude desktop app, signed in           | Works out of the box, including the Microsoft Store version.                                                                  |
| Claude Code CLI only                    | Works if you have signed in with `claude` at least once. Run `claude` and `/login` if the flyout says your sign-in expired.   |
| Codex CLI or app signed in with ChatGPT | A Codex tab appears. API-key sign-ins have no plan limits and are not shown.                                                  |
| Cursor signed in                        | A Cursor tab appears with the billing cycle's included usage.                                                                 |
| Antigravity signed in                   | Turn on _Settings > Google Antigravity_ (at your own risk, see its terms); then a tab appears. Its sign-in lasts an hour.     |
| GitHub CLI signed in, with Copilot      | A Copilot tab appears with this month's quotas. Copilot in an editor alone is not enough: run `gh auth login` once.           |
| Only some services                      | Only those get a tab. With a single service, the tabs disappear and the flyout looks like a dedicated widget.                 |
| Signed out everywhere                   | The flyout asks you to sign in. Limvo checks again every two minutes, no restart needed.                                      |
| Custom tool folders                     | `CLAUDE_CONFIG_DIR` and `CODEX_HOME` are honoured the same way the CLIs honour them.                                          |
| Two Claude Code or Codex accounts       | Add the second one's folder in _Settings > Extra accounts_. See [Several accounts](#several-accounts).                        |
| Several monitors                        | Each taskbar gets a reading (turn off _On every monitor_ to keep only the main one). Flyout and card open where you use them. |
| Auto-hide taskbar                       | The reading hides with the taskbar and returns with it.                                                                       |
| Full-screen game, video or presentation | The reading steps aside on that monitor only. Live wallpapers and full-screen windows on other monitors do not hide it.       |
| Vertical taskbar (Windows 10)           | The taskbar reading is not shown; tray icon, flyout and card work.                                                            |
| Windows 10                              | No Mica, so the flyout uses a solid surface. Everything else is the same.                                                     |

## Privacy and security

- No telemetry, analytics or crash reporting. The only network requests are
  the ones each service's own app makes for its usage screen (the usage, and
  for some the plan or the list of models), sent with that service's token to
  that service's host only, over HTTPS, and the update check described below.
  A service that answers with a redirect is refused rather than followed, so
  no request to a service reaches another host.
- Updates: the Store version has no update check of its own; the Store
  delivers its updates. The installer version reads, twice a day,
  `latest.json` of the newest release on GitHub (`github.com`, which serves the
  file from its own download servers). The request carries no token and no data
  about you. An update downloads only when you choose _Update_, and installs
  only if the installer's signature matches the public key built into Limvo.
  The private half of that key lives only in this repository's protected
  release environment, so only an installer the release workflow signed can
  install.
  Turn it off in _Settings > Check for updates_.
- Tokens stay in memory while a reading is taken and are never logged,
  stored or shown. Logs record which source was used, HTTP status codes and
  errors. Folders in your user profile appear in them as `%USERPROFILE%`, and
  accounts by their id, so the user name and the names you gave accounts stay
  out of a log you share.
- Session files: for the split by project, Limvo reads the Claude Code and
  Codex session files on this computer and keeps only token counts, model
  names, times and project folder names, in memory. The conversations are
  never kept. The name of the period's top project is also kept in the
  flyout's local storage, for the period summary. Nothing of it leaves the
  computer, and a network path found in a session file is never opened.
- Claude Code's `settings.json` is the one file of another app Limvo writes,
  and only when you turn on _Claude Code status line_: it adds `statusLine`
  and keeps every other setting as it was, in its order. A status line of
  your own is never replaced, and a file that is not plain JSON is left
  alone. Turning the switch off removes only Limvo's own entry, and the
  saved line with it.
- `status.json` is written only while _Share with other apps_ is on, with
  the numbers the flyout shows and each account's name, and nothing about
  sign-ins, folders or errors. It is marked as stopped when Limvo quits and removed when the
  switch goes off. _Export history_ writes only where you choose in the
  save dialog; the interface never names a path.
- Copilot is read with the GitHub CLI's token, sent only to `api.github.com`.
  Like every other sign-in, Limvo only reads it.
- Everything that touches credentials, the network and the system lives in the
  Rust core (`src-tauri/src`). The interface runs with a strict content
  security policy and can only call the commands listed in
  [`src-tauri/src/commands.rs`](src-tauri/src/commands.rs).
- Logs: `%LOCALAPPDATA%\io.github.michu1810.limvo\logs`. Settings:
  `%APPDATA%\io.github.michu1810.limvo\settings.json`, and beside them
  `statusline.json`, the line for Claude Code's status line while it is on,
  with the folder of each Claude account so a session shows its own
  account's line, and `status.json`, the readings for other programs while
  that is on.
- What Limvo reads (another app's sign-in, decrypted with DPAPI where that
  app encrypts it, and Windows Credential Manager entries) is what password
  stealers read too, so a security product may look at it twice. The
  difference is in the code: every file and entry is listed in
  [How it works](#how-it-works), each token goes only to its own service, and
  nothing is written back or sent anywhere else. The installer from GitHub is
  not code-signed yet; the Store version is signed by Microsoft.

Found a security problem? Please follow [SECURITY.md](SECURITY.md) instead of
opening a public issue.

## Code signing policy

Free code signing provided by [SignPath.io](https://signpath.io), certificate
by [SignPath Foundation](https://signpath.org). Signing starts with the first
release after the project is approved; earlier releases stay unsigned.

- Only installers built by the
  [Release workflow](.github/workflows/release.yml) from a tag in this
  repository are signed, the app inside them included. Nothing built on a
  personal machine is ever submitted.
- Committers and reviewers: [@michu1810](https://github.com/michu1810).
- Approvers: [@michu1810](https://github.com/michu1810). Each signing request
  is approved by hand.
- Privacy policy: Limvo sends no data anywhere except the usage requests to
  the services you are signed in to and the update check, as described in
  [Privacy and security](#privacy-and-security).

Details for maintainers are in [docs/CODE-SIGNING.md](docs/CODE-SIGNING.md).

## Troubleshooting

| Symptom                              | Try this                                                                                          |
| ------------------------------------ | ------------------------------------------------------------------------------------------------- |
| A service has no tab                 | Sign in to that service's own app on this computer. Limvo checks again every two minutes.         |
| _Your ... sign-in expired_           | Open that service's app (or run `claude` / `codex`); they renew the sign-in themselves.           |
| _Offline. Last reading ..._          | No connection to the service, or it asked to slow down. Limvo retries with back-off.              |
| The taskbar reading is missing       | Check _Settings > Show in taskbar_, a full-screen window on that monitor, or a vertical taskbar.  |
| Numbers look stale                   | _Refresh_ in the flyout. Adaptive mode slows down after five idle minutes.                        |
| No projects in the flyout            | Projects come from Claude Code or Codex sessions on this computer; chats in a browser leave none. |
| Status line: _Limvo is not running_  | Start Limvo; the line comes back with the next reading.                                           |
| _Claude Code status line_ greyed out | You have a status line of your own in Claude Code; Limvo leaves it alone.                         |
| Something else                       | Attach the newest file from the logs folder to an issue. It has no tokens; look it over first.    |

## Build from source

You need:

- [Node.js](https://nodejs.org) 22 or later
- [Rust](https://rustup.rs) (stable, 1.95 or later)
- Visual Studio Build Tools with the _Desktop development with C++_ workload
- WebView2 (preinstalled on Windows 11)

```powershell
winget install Rustlang.Rustup
winget install Microsoft.VisualStudio.2022.BuildTools --override "--quiet --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
```

Then:

```powershell
npm install
npm run tauri dev      # the app with hot reload
npm run dev            # only the interface, in a browser, with sample data
npm run check          # types, lint and unit tests
cd src-tauri; cargo test; cargo clippy --all-targets
npm run tauri build    # installer in src-tauri/target/release/bundle/nsis
```

`npm run tauri build` also signs the update package, so it needs an updater
key. Without the release key, make a local one and point the build at it. The
installer works as usual and still accepts official updates; only the update
package next to it carries your local signature, and nothing reads that:

```powershell
npx tauri signer generate -w "$env:USERPROFILE\.tauri\limvo-local.key"
$env:TAURI_SIGNING_PRIVATE_KEY = Get-Content "$env:USERPROFILE\.tauri\limvo-local.key" -Raw
$env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD = "<the password you chose, or empty>"
npm run tauri build
```

`npm run dev` serves the interface with built-in scenarios, which is the
quickest way to work on design: `?scenario=reference|fresh|tight|hot|reached|offline|auth|signedOut|error`,
`&more` for Cursor and Antigravity, `&copilot` for Copilot, `&accounts` for a second Claude account, `&codex=off`, `&pins=claude:weekly_all,codex:session`,
`&locale=he`, `&theme=dark`, and `&now=<ISO time>` for reproducible screenshots.
Open `/strip.html` and `/card.html` for the other windows.

### Service logos

The logos in [`public/brand`](public/brand) come from each owner's brand or
press page. They are trademarks of their owners, are used only to show which
service a reading belongs to, and are not covered by the MIT license (see
[public/brand/README.md](public/brand/README.md)). A file named
`<id>-dark.svg` is used on dark surfaces. Delete a file to see the Limvo mark
in its place.

| File                              | Logo           | Official source                                                   |
| --------------------------------- | -------------- | ----------------------------------------------------------------- |
| `claude.svg`                      | Claude         | [anthropic.com/press-kit](https://www.anthropic.com/press-kit)    |
| `codex.svg`, `codex-dark.svg`     | OpenAI         | [openai.com/brand](https://openai.com/brand/)                     |
| `cursor.svg`, `cursor-dark.svg`   | Cursor cube    | [cursor.com/brand](https://cursor.com/brand)                      |
| `antigravity.svg`                 | Antigravity    | [antigravity.google/press](https://antigravity.google/press)      |
| `copilot.svg`, `copilot-dark.svg` | GitHub Copilot | [primer/octicons](https://github.com/primer/octicons) (`copilot`) |

## Project layout

```
src/                 Interface (React 19, TypeScript)
  core/              Pure logic: pace, alerts, pins, the shared data model
  i18n/              Translations and Intl formatting
  ui/                Flyout, taskbar strip, desktop card, controls
src-tauri/src/       Core (Rust, Tauri 2)
  providers/         One module per service: claude, codex, cursor, antigravity, copilot
  poller.rs          One slot per service: schedule, back-off, adaptive refresh
  taskbar.rs         A reading on every taskbar, next to the notification area
  flyout.rs card.rs  Window placement and behaviour
fixtures/            Shared contract fixtures and anonymised API answers
docs/                Architecture notes, code signing and images
```

Read [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for the design, and
[CONTRIBUTING.md](CONTRIBUTING.md) to add a language or another service.

## Roadmap

- macOS menu bar version
- Code-signed GitHub installers through SignPath Foundation

## Terms of the services

Limvo reads your own plan usage with the sign-in each service's app keeps on
your computer, from endpoints those apps use themselves, and sends no
prompts. Some services restrict third-party use of their sign-in:

- Anthropic's [Claude Code legal and compliance page](https://code.claude.com/docs/en/legal-and-compliance)
  says third-party developers may not collect, store or intermediate
  Claude.ai credentials or session tokens.
- Google's [Antigravity terms](https://antigravity.google/terms) forbid using
  its OAuth tokens in third-party software, and violations may suspend your
  Antigravity access. Limvo therefore does not read Antigravity until you turn
  on _Settings > Google Antigravity_, at your own risk.

Whether a read-only tool like Limvo falls under these rules is for each
service to say; we know of no statement about usage readings either way. Keep it in
mind before you sign in to a service whose terms you are unsure about, and
use Limvo at your own risk.

## Disclaimer

Limvo is an independent open-source project. It is not affiliated with,
endorsed by or sponsored by Anthropic, OpenAI, Anysphere (Cursor), Google,
GitHub or Microsoft. Claude, ChatGPT, Codex, Cursor, Antigravity, GitHub and
GitHub Copilot are trademarks of their respective owners, used here only to describe what the app works with.

## License

[MIT](LICENSE). The service logos in `public/brand` are excluded; see above.
