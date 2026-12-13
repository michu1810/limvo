# Architecture

Limvo is a Tauri 2 application: a Rust core that owns everything touching
the system, and a React interface that only draws what the core reports.

```
          ┌──────────────── Rust core (src-tauri/src) ────────────────┐
          │                                                            │
 sign-in ─┤ providers/ claude codex cursor antigravity copilot (one per service)│
 files    │        │                  │                                │
          │        ▼                  ▼                                │
 ~/.claude│ activity.rs ──nudge──▶ poller.rs ── Vec<ProviderReport> ─┐ │
 ~/.codex │ (file events)     one slot per service: schedule,      │ │
          │                   back-off, last good snapshot         │ │
          │                                                      │     │
          │ settings.rs  tray.rs  flyout.rs  card.rs  taskbar.rs   │ │
          └────────────────────────────────────────────────────────┼─┘
                                                     events      │
                         ┌───────────────────────────────────────┘
                         ▼
          ┌──────────── Interface (src) ──────────────┐
          │ flyout window   strip window   card window │
          │ core/ pace, alerts, pins  i18n/ 11 langs   │
          └────────────────────────────────────────────┘
```

## The data model

`UsageSnapshot` (`src/core/snapshot.ts`, mirrored in
`src-tauri/src/snapshot.rs`) is provider-neutral, so Claude and Codex share
every screen:

- `headline`: the window that matters most, drawn large.
- `windows`: every other limit, such as a model cap or the five-hour session.
- `breakdown`: how the headline window splits across products.
- `plan`: the plan badge (`max_20x`, `chatgpt_plus`, ...), which also picks the
  plan colour in `tokens.css`.
- `extraUsage`: paid credits spent this period, when the service reports them.

`ProviderReport` wraps it with the provider's id and name and a state (`ok`, `offline`, `auth_required`,
`no_credentials`, `error`, `loading`). On failure the last good snapshot is
kept, so the interface can show it as stale instead of going blank.

Both sides are tested against `fixtures/report.sample.json`: the Rust test
round-trips it through serde, the TypeScript test checks that the field sets
match exactly. Renaming a field on one side fails a test.

## Services

Each service implements the `UsageProvider` trait in
`src-tauri/src/providers` (see [CONTRIBUTING](../CONTRIBUTING.md#add-a-service))
and is listed in `providers::all()`. Antigravity is listed only while
`allowAntigravity` is on (off by default, since Google's terms forbid its
sign-in in other apps), so until the user turns it on Limvo neither reads its
credential nor watches its folder; turning it on or off hands the poller a
new list, like a change of accounts. The host always reports every provider;
the interface hides the ones without a sign-in (`core/pins.ts`,
`visibleReports`), so signing in to a service makes its tab appear without a
restart.

| Service     | Sign-in it reads                                               | Endpoint                             | Activity folder                       |
| ----------- | -------------------------------------------------------------- | ------------------------------------ | ------------------------------------- |
| Claude      | Claude desktop app (DPAPI), then `~/.claude/.credentials.json` | `api.anthropic.com/api/oauth/usage`  | `~/.claude/projects`                  |
| Codex       | `~/.codex/auth.json` (ChatGPT sign-in)                         | `chatgpt.com/backend-api/wham/usage` | `~/.codex/sessions`                   |
| Cursor      | `state.vscdb` of the editor, SQLite opened read-only           | `api2.cursor.sh` dashboard service   | Cursor `workspaceStorage`             |
| Antigravity | Credential Manager entry `gemini:antigravity`                  | `cloudcode-pa.googleapis.com` quotas | `~/.gemini/antigravity/conversations` |
| Copilot     | GitHub CLI: Credential Manager `gh:github.com:`, `hosts.yml`   | `api.github.com` Copilot quotas      | none                                  |

A service whose sign-in lives in a folder (Claude Code, Codex) can have
extra accounts (`accounts.rs`): each is the same provider bound to another
folder, with the report id `<service>~<n>` and `serviceId` naming the service
for its mark. The folder is chosen in the system dialog the core opens
(`add_account`); the interface never sends a path. Adding or removing one
hands the poller a new provider list (`PollerHandle::set_providers`), which
keeps the schedule and last reading of every provider that stays.

Windows come in four kinds: `session` (five hours), `weekly`, `monthly`
(a billing cycle, Cursor) and `scoped` (a weekly cap of one model, named by
its label: Claude model caps and Antigravity's per-model quotas). The kind
picks the label and the pace sentence.

## Local sessions

`local_usage` reads the session files the coding tools keep, for the split
by project and the map of hours. A provider names its files with
`local_sessions()`: Claude returns its `projects` folder, Codex its
`sessions` folder; the other services have none. The flyout asks with the
`local_usage` command whenever it opens or a reading arrives; the core
answers from an index per folder:

- A Claude Code transcript only grows, so each file is read on from the
  offset the last pass reached; a line without its newline waits for the
  next pass, and a file that got shorter is read again. A Codex session is
  small and may be compressed (`.jsonl.zst`) when it closes, so a changed one
  is read again whole.
- A response counts once, by its id: Claude Code repeats a response on a
  line per content block, sometimes with a smaller count while it streams,
  so the largest count of an id wins. Codex logs `token_usage_record` with a
  response id; older sessions only `token_count`, counted when the running
  total grows.
- Each response weighs its model's list price per token type (`price.rs`),
  fast mode twice. The interface gets shares, and for Claude Code the
  period's total as `apiCostUsd`, which it shows only with _API cost
  estimate_ on; a project's part is its share of that total. Codex weights
  are proportions whose level means nothing, so Codex sends no total.
- Claude Code names a transcript folder after the working directory with
  every other character than a letter or digit turned into `-`. The project
  is the ancestor of a recorded `cwd` whose name that is, and its worktrees
  (`.claude/worktrees/<name>`) count as the repository. Codex projects are
  the nearest folder with a `.git` above the working directory. A network
  path (`\\server\share`) is taken as it is and never looked at, so a line in
  a session file cannot make Windows contact another computer.
- Passes closer than 15 seconds reuse the last one. The default Claude Code
  folder is read once at start-up in the background, so the first answer is
  ready when the flyout opens. Checked against an independent script on real
  transcripts: a cold pass over two weeks of them (229 files) takes about 3 seconds in
  a release build, a warm one about 13 ms.

## Claude Code's status line

`statusline.rs` has three parts. The flyout words a line per Claude account
(`ui/statusLine.ts`) and hands it to `publish_statusline`, which saves it as
`statusline.json` next to the settings while Limvo's status line is on. It
is sent again when the words change, when the switch is turned on and every
ten minutes, so a steady reading never looks stale; every exit of the app
(`RunEvent::Exit`) marks the file as stopped.
`limvo.exe --statusline`, handled in `main.rs` before Tauri starts, finds the
account whose folder holds the session's transcript (from Claude Code's
stdin), colours the line with ANSI codes and exits; a line older than 45
minutes, or one the app marked when it quit, prints as _Limvo is not
running_. `set_statusline` writes the `statusLine` key of the
`settings.json` of the main Claude Code folder and of every extra Claude
account's folder, through an order-keeping map and in the file's own
indentation and line endings, and refuses to replace one it did not write. The Store build points the command at its `limvo.exe` alias,
since the package folder cannot be started from outside. Checked with a
locally registered package (`scripts/pack-msix.ps1`, then
`Add-AppxPackage -Register`): through the alias the command prints to piped
output in Git Bash and PowerShell, and it reads the line from the package's
own AppData as well as the real one.

## Readings for other programs

`status.rs` saves every report as `status.json` next to the settings,
while _Share with other apps_ is on: the poller calls it with each
`report-updated`. Only states, plan ids and the windows go in (no
`detail`, folders or usage page). `limvo.exe --status`, handled in
`main.rs` before Tauri starts like `--statusline`, prints the file with
`running` added (not marked stopped and written within 45 minutes) and exits
with 1 when that is false. Turning the switch off removes the file, and
every exit marks it stopped. The Store package's `AppData` is redirected
into the package, so other programs use the command, which runs inside it.

_Export history_ goes the other way: the history lives in the flyout's
storage, so the interface words the CSV (`core/historyCsv.ts`, ISO times,
commas between cells and dot decimals for scripts, formula-like cells
defused; Excel in a language with decimal commas needs its CSV import) and hands it to `export_history`,
which picks the path in the system save dialog and refuses more than 8 MB.

## Refreshing

One task in `poller.rs` owns all network access and fetches the services one
after another, so there is never more than one request in flight. Each service
has its own slot with its own due time, failure count and last good snapshot,
so one service failing never delays or blanks another. Everything else only
wakes the task:

| Trigger                        | Effect                                                                  |
| ------------------------------ | ----------------------------------------------------------------------- |
| Timer                          | Adaptive: 1 minute while active, 5 minutes idle. Or 2, 5 or 15 minutes. |
| A service's tool writes a file | Wakes the poller if the last reading is older than a minute.            |
| Flyout opens, _Refresh_        | Wakes the poller; within 10 seconds of the last reading it reuses it.   |
| Failure                        | Back-off from 30 seconds to 15 minutes; `Retry-After` is honoured.      |
| Signed out                     | Checks again every 2 minutes, since signing in happens elsewhere.       |

## Windows

All windows are declared in `tauri.conf.json` and created hidden at start-up;
they are shown, moved and hidden, never recreated.

- **flyout**: Mica, no frame, always on top. Opens above whatever opened it
  (tray icon, strip, card), clamped to the work area, and hides on blur like
  system flyouts. The interface reports its content height so the window hugs
  it.
- **strip**: a transparent tool window kept over the taskbar, left of the
  notification area. Every other monitor's taskbar (`Shell_SecondaryTrayWnd`)
  gets a copy, `strip-1`, `strip-2` and so on, built at run time from the
  same declaration; clicking one opens the flyout above it. A secondary
  taskbar draws its clock in XAML with no window to measure, so the copy
  keeps the Windows 11 clock width free. A strip that was minimised or hidden
  (Win+M, screen tools) is shown again on the next tick. It is not re-parented into `Shell_TrayWnd`, because a
  WebView2 child of the taskbar loses its transparency. Instead a watcher
  thread re-asserts its position and z-order every 400 ms and hides it for an
  auto-hidden taskbar or a full-screen window on the same monitor.
- **card**: a desktop gadget. It shows without taking focus, sinks to the
  bottom of the z-order when released, and saves its position when the drag
  ends.

Hidden WebView2 windows throttle their timers, so entrance animations are
started by a `flyout-shown` event from the core rather than by React mounting.

## Interface

- `src/core` is pure TypeScript with no React: pace projection, the budget
  to the reset, alert rules, the week history and taskbar pins, unit tested.
  The budget uses the projection's elapsed floor, so after the first tenth of
  the window its rate so far is over the budget exactly when the projection
  is over 100%. The budget line takes its warning colour from the pace label,
  so the two always agree.
- The flyout shows one tab per visible service (`ui/flyout/ProviderTabs.tsx`)
  and remembers the chosen tab. Plan colours are set per element with
  `data-plan`, so every tab, pin and taskbar reading wears its own service's
  colour.
- **Pins** are stored in the settings as `<provider>:<window>` keys, at most
  six, in the order they were turned on. `null` means each service's main
  limit. Pins of a signed-out service are skipped, and when none is left the
  taskbar falls back to the main limits instead of going empty.
- `src/i18n` holds the message catalogues. Only words are translated; numbers,
  dates and durations come from `Intl` for the active locale.
- `src/bridge` is the only place that talks to the host. `tauri.ts` calls the
  core; `browser.ts` serves scenarios so the interface runs in a plain browser.
- The tray icon and its menu are drawn by the core, which has no translations,
  so the flyout window (alive for the whole session) sends the translated texts
  down whenever the language or the reading changes. The tooltip lists the
  pinned limits, cut by whole lines to the 127 characters Windows allows.
- Provider marks come from `public/brand/<id>.svg` (and `<id>-dark.svg` for
  dark surfaces) on the user's machine; without them the Limvo mark is drawn.

The week history (`core/history.ts`) keeps the running period's readings,
the previous period's readings thinned out to 160, for its grey curve on
the chart, and the peaks of eight periods before. A busy period that would
pass 600 readings drops every other older reading instead of its start, so
the chart and today's share always span the whole period. Today's share
(`core/today.ts`) starts from the last reading before local midnight, within
twelve hours of it, and is hidden when there is none.

## Notifications

The flyout window evaluates each new report with `core/alerts.ts`. What has
been announced for each window is remembered in `localStorage`, keyed by
`<provider>:<window>` and reset time, so a restart never repeats a notification and turning
notifications back on never replays old news.

Only the main limit gets the forecast warning: once per period, when the
projection reaches 105% after the first tenth of the period has passed, and
only until a level such as 80% has been announced, which then carries the
news. Its body is the same budget the flyout shows. With the same switch,
once a day, a main limit whose share for today is used up while the pace is
tight or running hot says so; the day it last did is kept in `localStorage`.

With _Period summary_ on, the reset of a main limit is announced for every
period that saw any use (one noticed more than 12 hours late only if it was
busy), and its body adds the peak, the average peak of the periods before
(`core/summary.ts`) and the top project. The core only answers about the
running period, so the flyout keeps the top project of its last answer per
account (`limvo.topProjects.v1`) and names it only if it was counted over
the period that ended.

A five-hour session is told over by the clock (`core/sessions.ts`), since
Claude stops reporting a session once it lapses: once its reset time has
passed, a session that reached 80% is announced, unless that was more than
30 minutes ago. A reset the service moves by less than an hour, even after
it passed, is the same session, announced once at its new time. On a plan
whose main limit is the session, this is the only reset notification it
gets; the main limit's own is skipped for a session. The flyout reads again 30 seconds after such a reset, so the
notification comes on time.

Every notification passes `mayNotify` in `core/alerts.ts`: the main switch,
the services the user muted (by `serviceId`, so extra accounts follow their
service) and the quiet hours, in local time and past midnight when the end
comes first. What is held back is not kept for later.
