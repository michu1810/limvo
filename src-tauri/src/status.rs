//! The readings for other programs.
//!
//! With the switch on, every reading is saved as `status.json` next to the
//! settings, and `limvo.exe --status` prints it, for scripts, Rainmeter
//! skins, Stream Deck buttons and other status lines. Only numbers, reset
//! times, plan ids and the state of each service are written: no folders, no
//! diagnostic detail, nothing about the sign-in. Turning the switch off
//! removes the file.
//!
//! The Store build's own `AppData` is redirected into its package, so other
//! programs reach the file through `limvo.exe --status`, which runs inside it.

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::snapshot::{ProviderReport, ReportState, UsageWindow, WindowKind};

/// The argument that prints the saved readings.
pub const FLAG: &str = "--status";
const FILE_NAME: &str = "status.json";
/// Raised when a field changes meaning; new fields alone keep it.
const SCHEMA: u32 = 1;
/// Readings older than this were left by an app that stopped without saying so.
const STALE_AFTER_MS: i64 = 45 * 60_000;
/// Bounds on what is saved, whatever the poller holds.
const MAX_SERVICES: usize = 16;
const MAX_LIMITS: usize = 16;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct StatusFile {
    schema: u32,
    /// RFC 3339.
    written_at: String,
    /// The app quit; the readings are only what was known then.
    #[serde(default)]
    stopped: bool,
    services: Vec<Reading>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Reading {
    /// The account: `claude`, or `claude~2` for an extra one.
    id: String,
    /// The service: `claude`, `codex`, `cursor`, `antigravity` or `copilot`.
    service: String,
    name: String,
    state: ReportState,
    /// The plan's id, for example `max_20x`.
    plan: Option<String>,
    /// RFC 3339 instant of the reading.
    fetched_at: Option<String>,
    headline: Option<Limit>,
    limits: Vec<Limit>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Limit {
    id: String,
    kind: WindowKind,
    label: Option<String>,
    percent: f64,
    resets_at: Option<String>,
    period_seconds: Option<u64>,
}

impl From<&UsageWindow> for Limit {
    fn from(window: &UsageWindow) -> Self {
        Self {
            id: window.id.clone(),
            kind: window.kind,
            label: window.label.clone(),
            percent: window.percent,
            resets_at: window.resets_at.clone(),
            period_seconds: window.period_seconds,
        }
    }
}

fn file_path(config_dir: &Path) -> PathBuf {
    config_dir.join(FILE_NAME)
}

fn to_file(reports: &[ProviderReport], written_at: String) -> StatusFile {
    let services = reports
        .iter()
        .take(MAX_SERVICES)
        .map(|report| {
            let snapshot = report.snapshot.as_ref();
            Reading {
                id: report.provider_id.clone(),
                service: report.service_id.clone(),
                name: report.provider_name.clone(),
                state: report.state,
                plan: snapshot
                    .and_then(|s| s.plan.as_ref())
                    .map(|plan| plan.id.clone()),
                fetched_at: snapshot.map(|s| s.fetched_at.clone()),
                headline: snapshot.and_then(|s| s.headline.as_ref()).map(Limit::from),
                limits: snapshot
                    .map(|s| s.windows.iter().take(MAX_LIMITS).map(Limit::from).collect())
                    .unwrap_or_default(),
            }
        })
        .collect();
    StatusFile {
        schema: SCHEMA,
        written_at,
        stopped: false,
        services,
    }
}

/// Saves the readings of every service.
pub fn publish(config_dir: &Path, reports: &[ProviderReport]) -> std::io::Result<()> {
    fs::create_dir_all(config_dir)?;
    let file = to_file(reports, jiff::Timestamp::now().to_string());
    crate::statusline::write_atomically(&file_path(config_dir), &serde_json::to_vec_pretty(&file)?)
}

/// Removes the saved readings, when the switch is turned off.
pub fn forget(config_dir: &Path) {
    match fs::remove_file(file_path(config_dir)) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => log::warn!("the saved readings could not be removed: {error}"),
    }
}

/// Marks the saved readings as stopped when the app quits.
pub fn mark_stopped(config_dir: &Path) {
    let path = file_path(config_dir);
    let Some(mut file) = read_file(&path) else {
        return;
    };
    file.stopped = true;
    if let Ok(bytes) = serde_json::to_vec_pretty(&file) {
        let _ = crate::statusline::write_atomically(&path, &bytes);
    }
}

fn read_file(path: &Path) -> Option<StatusFile> {
    serde_json::from_slice(&fs::read(path).ok()?).ok()
}

/// What `--status` prints: the saved readings and whether they are current.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Output {
    /// Limvo is running and the readings are fresh.
    running: bool,
    #[serde(flatten)]
    file: Option<StatusFile>,
}

fn render(file: Option<StatusFile>, now_ms: i64) -> (bool, String) {
    let running = file.as_ref().is_some_and(|file| {
        let written = file
            .written_at
            .parse::<jiff::Timestamp>()
            .map_or(0, jiff::Timestamp::as_millisecond);
        !file.stopped && now_ms - written <= STALE_AFTER_MS
    });
    let output = Output { running, file };
    let text = serde_json::to_string_pretty(&output).unwrap_or_else(|_| "{}".to_owned());
    (running, text)
}

/// `limvo.exe --status`: prints the saved readings as JSON. Exits with 0
/// while Limvo is running with fresh readings and 1 otherwise, so a script
/// can tell without parsing.
pub fn run(config_dir: &Path) -> i32 {
    let file = read_file(&file_path(config_dir));
    let (running, text) = render(file, jiff::Timestamp::now().as_millisecond());
    println!("{text}");
    i32::from(!running)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::snapshot::{PlanBadge, Severity, UsageSnapshot};

    fn report() -> ProviderReport {
        let weekly = UsageWindow {
            id: "weekly_all".into(),
            kind: WindowKind::Weekly,
            label: None,
            percent: 51.0,
            resets_at: Some("2026-11-10T07:00:00Z".into()),
            period_seconds: Some(604_800),
            severity: Severity::Normal,
        };
        ProviderReport {
            provider_id: "claude".into(),
            service_id: "claude".into(),
            provider_name: "Claude".into(),
            state: ReportState::Ok,
            snapshot: Some(UsageSnapshot {
                provider_id: "claude".into(),
                provider_name: "Claude".into(),
                plan: Some(PlanBadge {
                    id: "max_20x".into(),
                    label: "Max 20×".into(),
                }),
                fetched_at: "2026-11-05T07:00:00Z".into(),
                headline: Some(weekly),
                windows: Vec::new(),
                breakdown: Vec::new(),
                extra_usage: None,
                usage_page_url: Some("https://claude.ai/settings/usage".into()),
            }),
            detail: Some("never written".into()),
        }
    }

    #[test]
    fn writes_numbers_and_leaves_detail_out() {
        let file = to_file(&[report()], "2026-11-05T07:00:00Z".into());
        let text = serde_json::to_string(&file).unwrap();
        assert!(!text.contains("never written"));
        assert!(!text.contains("claude.ai"));
        let service = &file.services[0];
        assert_eq!(service.plan.as_deref(), Some("max_20x"));
        let headline = service.headline.as_ref().unwrap();
        assert_eq!(
            (headline.id.as_str(), headline.percent),
            ("weekly_all", 51.0)
        );
    }

    #[test]
    fn tells_fresh_readings_from_stale_and_stopped_ones() {
        let written = "2026-11-05T07:00:00Z";
        let at = written.parse::<jiff::Timestamp>().unwrap().as_millisecond();
        let file = to_file(&[report()], written.into());
        assert!(render(Some(file.clone()), at + 60_000).0);
        assert!(!render(Some(file.clone()), at + STALE_AFTER_MS + 1).0);
        let stopped = StatusFile {
            stopped: true,
            ..file
        };
        assert!(!render(Some(stopped), at).0);
        let (running, text) = render(None, at);
        assert!(!running);
        assert!(text.contains("\"running\": false"));
    }

    #[test]
    fn round_trips_through_disk() {
        let dir = std::env::temp_dir().join(format!("limvo-status-{}", std::process::id()));
        publish(&dir, &[report()]).unwrap();
        let saved = read_file(&file_path(&dir)).unwrap();
        assert_eq!(saved.services.len(), 1);
        mark_stopped(&dir);
        assert!(read_file(&file_path(&dir)).unwrap().stopped);
        forget(&dir);
        assert!(!file_path(&dir).exists());
        let _ = fs::remove_dir_all(dir);
    }
}
