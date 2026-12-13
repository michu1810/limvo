//! Commands the UI may invoke. Names match `src/bridge/tauri.ts`.

// Tauri hands command arguments over by value.
#![allow(clippy::needless_pass_by_value)]

use std::sync::PoisonError;

use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_autostart::ManagerExt as _;
use tauri_plugin_opener::OpenerExt;

use crate::accounts::{self, Account, AccountError, Service};
use crate::flyout;
use crate::local_usage::{self, LocalUsage};
#[cfg(windows)]
use crate::package;
use crate::settings::{Settings, SettingsPatch};
use crate::snapshot::ProviderReport;
use crate::statusline::{self, InstallState, Line as StatusLine};
use crate::system::{self, HostInfo};
use crate::updater::{self, AvailableUpdate};
use crate::{AppState, card, events, tray, widgets};

/// What a command answers when the window asks before `setup` has managed
/// the app's state. Commands never use `state()`, which would panic there and
/// abort a release build (see `clippy.toml`).
const STARTING: &str = "Limvo is still starting";

/// One report per provider, in the order the interface lists them.
#[tauri::command]
pub fn get_reports(state: State<'_, AppState>) -> Vec<ProviderReport> {
    state.poller.reports()
}

#[tauri::command]
pub fn refresh(state: State<'_, AppState>) {
    state.poller.refresh_now();
}

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> Settings {
    state
        .settings
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
}

#[tauri::command]
pub fn update_settings(app: AppHandle, patch: SettingsPatch) -> Result<Settings, String> {
    apply_patch(&app, patch)
}

/// Applies a partial update, saves it, tells every window and puts it into effect.
pub fn apply_patch(app: &AppHandle, mut patch: SettingsPatch) -> Result<Settings, String> {
    if let Some(Some(code)) = &patch.locale
        && !is_locale_tag(code)
    {
        patch.locale = None;
    }
    let state = app.try_state::<AppState>().ok_or(STARTING)?;
    let (before, after) = {
        let mut settings = state
            .settings
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let before = settings.clone();
        settings.apply(patch);
        (before, settings.clone())
    };
    state
        .store
        .save(&after)
        .map_err(|error| error.to_string())?;

    if before.refresh != after.refresh {
        state.poller.set_mode(after.refresh);
    }
    #[cfg(windows)]
    crate::taskbar::set_enabled(after.show_strip);
    #[cfg(windows)]
    crate::taskbar::set_all_taskbars(after.strip_all_monitors);
    if before.shortcut != after.shortcut {
        crate::hotkey::apply(app, after.shortcut);
    }
    if before.desktop_card != after.desktop_card {
        card::set_visible(app, after.desktop_card, after.card_position);
    }
    if before.allow_antigravity != after.allow_antigravity {
        crate::apply_providers(app, &after);
    }
    if before.share_status != after.share_status {
        if after.share_status {
            crate::share_status(app, &state.poller.reports());
        } else if let Ok(dir) = app.path().app_config_dir() {
            // Under the settings lock, after any write the poller started.
            let settings = state
                .settings
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            if !settings.share_status {
                crate::status::forget(&dir);
            }
        }
    }
    app.emit(events::SETTINGS_UPDATED, &after)
        .map_err(|error| error.to_string())?;
    Ok(after)
}

// Async, so the Store build's startup task is awaited off the main thread.
#[tauri::command]
pub async fn get_launch_at_login(app: AppHandle) -> bool {
    #[cfg(windows)]
    if package::is_packaged() {
        return package::launch_at_login().await.unwrap_or_else(|error| {
            log::warn!("reading the startup task failed: {error}");
            false
        });
    }
    app.autolaunch().is_enabled().unwrap_or(false)
}

#[tauri::command]
pub async fn set_launch_at_login(app: AppHandle, enabled: bool) -> Result<bool, String> {
    #[cfg(windows)]
    if package::is_packaged() {
        return package::set_launch_at_login(enabled).await;
    }
    let autolaunch = app.autolaunch();
    let result = if enabled {
        autolaunch.enable()
    } else {
        autolaunch.disable()
    };
    result.map_err(|error| error.to_string())?;
    Ok(autolaunch.is_enabled().unwrap_or(enabled))
}

#[tauri::command]
pub fn system_locales() -> Vec<String> {
    system::preferred_languages()
}

#[tauri::command]
pub fn host_info() -> HostInfo {
    system::host_info()
}

/// Opens a provider's own usage page. Only the URL from that provider's
/// reading is accepted, so the UI cannot be used to open arbitrary links.
#[tauri::command]
pub fn open_usage_page(
    app: AppHandle,
    state: State<'_, AppState>,
    provider_id: String,
) -> Result<(), String> {
    let Some(url) = state
        .poller
        .report(&provider_id)
        .and_then(|report| report.snapshot)
        .and_then(|snapshot| snapshot.usage_page_url)
    else {
        return Ok(());
    };
    if !url.starts_with("https://") {
        return Err("refusing a non-HTTPS usage page".into());
    }
    flyout::hide(&app);
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn fit_flyout(app: AppHandle, height: f64) {
    flyout::fit(&app, height);
}

#[tauri::command]
pub fn fit_strip(width: f64) {
    #[cfg(windows)]
    crate::taskbar::set_content_width(width);
    #[cfg(not(windows))]
    let _ = width;
}

/// Opens or closes the flyout above the taskbar strip that was clicked.
#[tauri::command]
pub fn toggle_flyout(app: AppHandle, window: tauri::WebviewWindow) {
    flyout::toggle_from_strip(&app, window.label());
}

/// The system-wide shortcut that is active, for the settings panel.
#[tauri::command]
pub fn shortcut_label() -> Option<&'static str> {
    crate::hotkey::active_label()
}

#[tauri::command]
pub fn hide_flyout(app: AppHandle) {
    flyout::hide(&app);
}

#[tauri::command]
pub fn localize_tray(
    app: AppHandle,
    state: State<'_, AppState>,
    tooltip: String,
    refresh: String,
    quit: String,
) {
    tray::localize(&app, &state.tray, &tooltip, &refresh, &quit);
}

/// New content for the card on the Widgets board, worded by the flyout.
#[tauri::command]
pub fn update_widget(card: widgets::CardData) {
    widgets::publish(card);
}

/// Adds an account of `service` signed in from a folder the user picks in
/// the system dialog. The interface never sees or sends the path: it gets
/// the saved settings, or an error code (`cancelled`, `too_many`,
/// `default_folder`, `duplicate`, `no_sign_in`) to explain.
#[tauri::command]
pub async fn add_account(
    app: AppHandle,
    service: Service,
    label: String,
    title: String,
) -> Result<Settings, String> {
    let title: String = title.chars().take(80).collect();
    let Some(folder) = pick_folder(&app, title).await else {
        return Err("cancelled".into());
    };
    let folder = accounts::canonical(&folder).ok_or_else(|| AccountError::NoSignIn.to_string())?;
    let default_folder = service
        .default_folder()
        .and_then(|dir| accounts::canonical(&dir));
    let has_sign_in = folder.join(service.sign_in_file()).is_file();
    let state = app.try_state::<AppState>().ok_or(STARTING)?;
    let existing = state
        .settings
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .accounts
        .clone();
    accounts::check_new(
        &existing,
        service,
        &folder,
        default_folder.as_deref(),
        has_sign_in,
    )
    .map_err(|error| error.to_string())?;

    let id = accounts::next_id(&existing, service);
    let account = Account {
        label: accounts::clean_label(&label, &id),
        id,
        service,
        folder,
    };
    log::info!("adding {} as {}", account.service.name(), account.id);
    if account.service == Service::Claude {
        follow_statusline(&account.folder, true);
    }
    change_accounts(&app, |accounts| accounts.push(account))
}

/// Forgets an extra account. Its folder and sign-in stay as they are, except
/// for Limvo's status line, which goes with it.
#[tauri::command]
pub fn remove_account(app: AppHandle, id: String) -> Result<Settings, String> {
    let leaving = app.try_state::<AppState>().and_then(|state| {
        state
            .settings
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .accounts
            .iter()
            .find(|account| account.id == id && account.service == Service::Claude)
            .map(|account| account.folder.clone())
    });
    if let Some(folder) = leaving {
        follow_statusline(&folder, false);
    }
    change_accounts(&app, |accounts| accounts.retain(|account| account.id != id))
}

#[tauri::command]
pub fn rename_account(app: AppHandle, id: String, label: String) -> Result<Settings, String> {
    change_accounts(&app, |accounts| {
        if let Some(account) = accounts.iter_mut().find(|account| account.id == id) {
            account.label = accounts::clean_label(&label, &id);
        }
    })
}

/// Saves a change to the accounts and puts it into effect: the poller reads
/// the new list, the activity watch follows its folders, every window hears.
fn change_accounts(
    app: &AppHandle,
    change: impl FnOnce(&mut Vec<Account>),
) -> Result<Settings, String> {
    let state = app.try_state::<AppState>().ok_or(STARTING)?;
    let after = {
        let mut settings = state
            .settings
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        change(&mut settings.accounts);
        settings.clone()
    };
    state
        .store
        .save(&after)
        .map_err(|error| error.to_string())?;
    crate::apply_providers(app, &after);
    app.emit(events::SETTINGS_UPDATED, &after)
        .map_err(|error| error.to_string())?;
    Ok(after)
}

async fn pick_folder(app: &AppHandle, title: String) -> Option<std::path::PathBuf> {
    use tauri_plugin_dialog::DialogExt;

    let (sender, receiver) = tokio::sync::oneshot::channel();
    // The dialog belongs to the flyout, which stays open behind it, so the
    // new account or the reason it was refused shows where the user asked.
    flyout::hold_open(true);
    let mut dialog = app.dialog().file().set_title(title);
    if let Some(window) = app.get_webview_window(flyout::LABEL) {
        dialog = dialog.set_parent(&window);
    }
    dialog.pick_folder(move |folder| {
        let _ = sender.send(folder);
    });
    let picked = receiver.await.ok().flatten();
    flyout::hold_open(false);
    if let Some(window) = app.get_webview_window(flyout::LABEL) {
        let _ = window.set_focus();
    }
    picked?.into_path().ok()
}

/// The longest export accepted: the history of every account is far smaller.
const MAX_EXPORT_BYTES: usize = 8 * 1024 * 1024;

/// Saves the history the flyout keeps as a CSV file, where the user picks
/// in the system dialog. The interface hands over the content only; the path
/// never leaves the core. Answers `false` when the dialog was closed.
#[tauri::command]
pub async fn export_history(app: AppHandle, csv: String, title: String) -> Result<bool, String> {
    if csv.len() > MAX_EXPORT_BYTES {
        return Err("too_large".into());
    }
    let title: String = title.chars().take(80).collect();
    let Some(path) = pick_save_file(&app, title).await else {
        return Ok(false);
    };
    // A byte order mark, so Excel reads the names of projects and services as UTF-8.
    let mut bytes = Vec::with_capacity(csv.len() + 3);
    bytes.extend_from_slice(b"\xEF\xBB\xBF");
    bytes.extend_from_slice(csv.as_bytes());
    std::fs::write(&path, bytes).map_err(|error| {
        log::warn!("the history could not be exported: {error}");
        "write_failed".to_owned()
    })?;
    Ok(true)
}

async fn pick_save_file(app: &AppHandle, title: String) -> Option<std::path::PathBuf> {
    use tauri_plugin_dialog::DialogExt;

    let (sender, receiver) = tokio::sync::oneshot::channel();
    // As with the folder dialog, the flyout stays open behind it.
    flyout::hold_open(true);
    let mut dialog = app
        .dialog()
        .file()
        .set_title(title)
        .set_file_name("limvo-history.csv")
        .add_filter("CSV", &["csv"]);
    if let Some(window) = app.get_webview_window(flyout::LABEL) {
        dialog = dialog.set_parent(&window);
    }
    dialog.save_file(move |path| {
        let _ = sender.send(path);
    });
    let picked = receiver.await.ok().flatten();
    flyout::hold_open(false);
    if let Some(window) = app.get_webview_window(flyout::LABEL) {
        let _ = window.set_focus();
    }
    picked?.into_path().ok()
}

/// How the work logged by an account's coding tool splits between projects
/// over the current period of its main limit, and its hours over two weeks.
/// `None` for a service without local session files.
#[tauri::command]
pub async fn local_usage(app: AppHandle, provider_id: String) -> Option<LocalUsage> {
    // The flyout asks as soon as it loads, which can be before `setup` has
    // managed the state. `state()` would panic there, and a release build
    // aborts on a panic: it must be `try_state`, and the flyout asks again
    // with the first reading.
    let state = app.try_state::<AppState>()?;
    let accounts = state
        .settings
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .accounts
        .clone();
    // Only Claude Code and Codex keep session files, so Antigravity is never needed here.
    let source = crate::providers::all(&accounts, false)
        .into_iter()
        .find(|provider| provider.id() == provider_id)?
        .local_sessions()?;
    let now = jiff::Timestamp::now().as_millisecond();
    let since = state
        .poller
        .report(&provider_id)
        .and_then(|report| report.snapshot)
        .and_then(|snapshot| snapshot.headline)
        .and_then(|headline| local_usage::period_start(&headline, now))
        .unwrap_or(now - local_usage::DEFAULT_PERIOD_MS);
    tauri::async_runtime::spawn_blocking(move || local_usage::read(&source, since, now))
        .await
        .ok()
        .flatten()
}

/// The newer version found by the last check, if any.
#[tauri::command]
pub fn get_update(app: AppHandle) -> Option<AvailableUpdate> {
    updater::available(&app)
}

/// Installs the update that was found. Only the one from the verified feed
/// can be installed: the interface names no version, URL or file.
#[tauri::command]
pub async fn install_update(app: AppHandle) -> Result<(), String> {
    updater::install(&app).await
}

#[tauri::command]
pub fn quit(app: AppHandle) {
    app.exit(0);
}

/// Whether Claude Code's status line is Limvo's, someone else's or none,
/// as the main Claude Code folder has it.
#[tauri::command]
pub fn statusline_state() -> InstallState {
    crate::providers::claude::default_folder().map_or(InstallState::Unavailable, |folder| {
        statusline::state(&folder)
    })
}

/// Turns Limvo's line in Claude Code's status line on or off, in the main
/// Claude Code folder and in the folder of every extra Claude account, so a
/// session of any account shows its own line. A folder with a status line of
/// the user's own keeps it.
#[tauri::command]
pub fn set_statusline(app: AppHandle, enabled: bool) -> Result<InstallState, String> {
    let Some(main) = crate::providers::claude::default_folder() else {
        return Ok(InstallState::Unavailable);
    };
    let exe = statusline_exe().ok_or("Limvo could not find its own program file")?;
    // Turning off needs no command, so it works whatever the path holds.
    let command = match statusline::command_for(&exe) {
        Some(command) => command,
        None if enabled => {
            log::warn!("Limvo's path cannot be written into a shell command safely");
            return Ok(InstallState::UnsafePath);
        }
        None => String::new(),
    };
    let extra: Vec<std::path::PathBuf> = app
        .try_state::<AppState>()
        .map(|state| {
            state
                .settings
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .accounts
                .iter()
                .filter(|account| account.service == Service::Claude)
                .map(|account| account.folder.clone())
                .collect()
        })
        .unwrap_or_default();
    // The main folder first: its state is the switch's, so extra accounts
    // never end up with a line the switch does not show.
    let state = statusline::set(&main, enabled, &command).map_err(|error| error.to_string())?;
    // Only when the main folder took the change; a status line of the user's
    // own there means the switch stays as it is everywhere.
    let took = state
        == if enabled {
            InstallState::On
        } else {
            InstallState::Off
        };
    for folder in extra.iter().filter(|_| took) {
        if let Err(error) = statusline::set(folder, enabled, &command) {
            log::warn!("an extra account's status line could not be changed: {error}");
        }
    }
    if took
        && !enabled
        && let Ok(dir) = app.path().app_config_dir()
    {
        statusline::forget(&dir);
    }
    log::info!("Claude Code status line: {state:?}");
    Ok(state)
}

/// Gives an extra Claude account added while the status line is on the same
/// line, or takes it from one being removed.
fn follow_statusline(folder: &std::path::Path, enabled: bool) {
    if statusline_state() != InstallState::On {
        return;
    }
    let command = if enabled {
        match statusline_exe().and_then(|exe| statusline::command_for(&exe)) {
            Some(command) => command,
            None => return,
        }
    } else {
        String::new()
    };
    if let Err(error) = statusline::set(folder, enabled, &command) {
        log::warn!("an extra account's status line could not be changed: {error}");
    }
}

/// At start-up, points Limvo's status line in every Claude Code folder at the
/// program that is running, in case Limvo moved. Development builds leave it
/// alone, so trying one never takes the status line from the installed app.
pub fn keep_statusline_current(accounts: &[Account]) {
    if cfg!(debug_assertions) {
        return;
    }
    let Some(command) = statusline_exe().and_then(|exe| statusline::command_for(&exe)) else {
        return;
    };
    let folders = crate::providers::claude::default_folder()
        .into_iter()
        .chain(
            accounts
                .iter()
                .filter(|account| account.service == Service::Claude)
                .map(|account| account.folder.clone()),
        );
    for folder in folders {
        match statusline::refresh(&folder, &command) {
            Ok(true) => log::info!("the Claude Code status line follows Limvo to its new place"),
            Ok(false) => {}
            Err(error) => log::warn!("the Claude Code status line could not be updated: {error}"),
        }
    }
}

/// The program Claude Code should run. The Store build lives in a folder no
/// other program may start it from, so it is started through the alias the
/// package registers instead.
fn statusline_exe() -> Option<std::path::PathBuf> {
    #[cfg(windows)]
    if package::is_packaged() {
        return std::env::var_os("LOCALAPPDATA").map(|dir| {
            std::path::PathBuf::from(dir)
                .join("Microsoft")
                .join("WindowsApps")
                .join("limvo.exe")
        });
    }
    std::env::current_exe().ok()
}

/// The lines for Claude Code's status line, worded by the flyout. Saved only
/// while Limvo's status line is on.
#[tauri::command]
pub fn publish_statusline(app: AppHandle, lines: Vec<StatusLine>, paused: String) {
    if statusline_state() != InstallState::On {
        return;
    }
    let Ok(dir) = app.path().app_config_dir() else {
        return;
    };
    // Sent from the flyout as soon as it loads, possibly before `setup` has
    // managed the state; the next reading sends it again.
    let Some(state) = app.try_state::<AppState>() else {
        return;
    };
    let accounts = state
        .settings
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .accounts
        .clone();
    // Only Claude accounts have a status line, so Antigravity is never needed here.
    let providers = crate::providers::all(&accounts, false);
    let folder_of = |id: &str| {
        providers
            .iter()
            .find(|provider| provider.id() == id)
            .and_then(|provider| provider.local_sessions())
            .and_then(|source| source.folder())
    };
    if let Err(error) = statusline::publish(&dir, lines, &paused, folder_of) {
        log::warn!("the status line could not be saved: {error}");
    }
}

/// A loose BCP 47 check: letters, digits and hyphens, as `Intl` accepts.
fn is_locale_tag(code: &str) -> bool {
    !code.is_empty()
        && code.len() <= 35
        && code.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
}

#[cfg(test)]
mod tests {
    use super::is_locale_tag;

    #[test]
    fn accepts_locale_tags_and_nothing_else() {
        assert!(is_locale_tag("pt-BR"));
        assert!(is_locale_tag("he"));
        assert!(!is_locale_tag(""));
        assert!(!is_locale_tag("../../etc"));
    }
}
