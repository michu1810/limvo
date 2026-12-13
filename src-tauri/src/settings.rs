//! User preferences, stored as JSON in the app's config folder.
//!
//! Unknown fields are kept when saving, so a newer version's settings survive
//! a run of an older one. Changes arrive as a [`SettingsPatch`]: only the
//! fields a request names are touched, so a stale window can never reset
//! options it does not show.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Deserializer, Serialize};

use crate::accounts::Account;

/// How often the provider is read.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum RefreshMode {
    /// About once a minute while Claude Code is in use, every few minutes otherwise.
    #[default]
    #[serde(rename = "adaptive")]
    Adaptive,
    #[serde(rename = "2m")]
    Every2Minutes,
    #[serde(rename = "5m")]
    Every5Minutes,
    #[serde(rename = "15m")]
    Every15Minutes,
}

/// The levels a main limit is announced at on its way up.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum NotifyLevels {
    /// 80% and 95%, then the limit.
    #[default]
    #[serde(rename = "standard")]
    Standard,
    /// 50%, 75% and 90%, then the limit.
    #[serde(rename = "early")]
    Early,
    /// Only when the limit is reached.
    #[serde(rename = "reached")]
    Reached,
}

/// Hours of the day, in local time, when no notification is shown: from
/// `start` up to `end`, past midnight when `end` comes first (22 to 7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuietHours {
    pub start: u8,
    pub end: u8,
}

impl QuietHours {
    /// Whole hours of one day, and not the same hour twice, which would mean
    /// either never or always.
    fn is_valid(self) -> bool {
        self.start < 24 && self.end < 24 && self.start != self.end
    }
}

/// The most services that can be muted, and the longest name one can have.
const MAX_MUTED: usize = 16;
const MAX_SERVICE_ID: usize = 40;

/// Top-left corner of the desktop card, in physical screen pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CardPosition {
    pub x: i32,
    pub y: i32,
}

// Each switch in the settings panel is one independent on/off preference.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    /// BCP 47 code, or `None` to follow the system language.
    pub locale: Option<String>,
    /// The reading docked in the taskbar.
    pub show_strip: bool,
    /// A reading on the taskbar of every monitor, not only the main one.
    pub strip_all_monitors: bool,
    /// Windows notifications when a limit gets close, is reached or resets.
    pub notifications: bool,
    /// When the main limit is announced on its way up.
    pub notify_levels: NotifyLevels,
    /// The early warning when the pace would empty the main limit before its reset.
    pub notify_forecast: bool,
    /// A notification when a five-hour session that got close to its limit resets.
    pub notify_session: bool,
    /// A short summary of a main limit's period when it ends.
    pub notify_summary: bool,
    /// Hours without notifications, or `None` for none.
    pub quiet_hours: Option<QuietHours>,
    /// Services (`claude`, `codex`, ...) whose notifications are off; extra
    /// accounts follow their service.
    pub muted_services: Vec<String>,
    /// The work of the coding tools at API list prices, next to their projects.
    pub show_api_cost: bool,
    /// The readings saved as `status.json` for other programs and `limvo.exe --status`.
    pub share_status: bool,
    /// Read Google Antigravity, whose terms forbid using its sign-in in other
    /// apps. Off until the user turns it on at their own risk.
    pub allow_antigravity: bool,
    pub refresh: RefreshMode,
    /// The card pinned to the desktop.
    pub desktop_card: bool,
    pub card_position: Option<CardPosition>,
    /// The system-wide shortcut that opens the flyout.
    pub shortcut: bool,
    /// Tint the interface with the colour of the account's plan.
    pub plan_colors: bool,
    /// Limits shown in the taskbar, as `<provider>:<window>`. `None` shows each provider's main limit.
    pub pinned: Option<Vec<String>>,
    /// Look for a newer Limvo on GitHub Releases now and then.
    pub check_updates: bool,
    /// Extra accounts, each signed in from its own folder. Changed only by
    /// the account commands, which pick the folder in the system dialog.
    pub accounts: Vec<Account>,
    #[serde(flatten)]
    other: serde_json::Map<String, serde_json::Value>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            locale: None,
            show_strip: true,
            strip_all_monitors: true,
            notifications: true,
            notify_levels: NotifyLevels::Standard,
            notify_forecast: true,
            notify_session: true,
            notify_summary: true,
            quiet_hours: None,
            muted_services: Vec::new(),
            show_api_cost: false,
            share_status: false,
            allow_antigravity: false,
            refresh: RefreshMode::Adaptive,
            desktop_card: false,
            card_position: None,
            shortcut: true,
            plan_colors: true,
            pinned: None,
            check_updates: true,
            accounts: Vec::new(),
            other: serde_json::Map::new(),
        }
    }
}

/// A partial update. A missing field means "leave as is"; for nullable
/// fields an explicit `null` clears the value, hence the nested options.
#[allow(clippy::option_option)]
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SettingsPatch {
    #[serde(default, deserialize_with = "present")]
    pub locale: Option<Option<String>>,
    pub show_strip: Option<bool>,
    pub strip_all_monitors: Option<bool>,
    pub notifications: Option<bool>,
    pub notify_levels: Option<NotifyLevels>,
    pub notify_forecast: Option<bool>,
    pub notify_session: Option<bool>,
    pub notify_summary: Option<bool>,
    #[serde(default, deserialize_with = "present")]
    pub quiet_hours: Option<Option<QuietHours>>,
    pub muted_services: Option<Vec<String>>,
    pub show_api_cost: Option<bool>,
    pub share_status: Option<bool>,
    pub allow_antigravity: Option<bool>,
    pub refresh: Option<RefreshMode>,
    pub desktop_card: Option<bool>,
    #[serde(default, deserialize_with = "present")]
    pub card_position: Option<Option<CardPosition>>,
    pub shortcut: Option<bool>,
    pub plan_colors: Option<bool>,
    #[serde(default, deserialize_with = "present")]
    pub pinned: Option<Option<Vec<String>>>,
    pub check_updates: Option<bool>,
}

/// Turns a field that is present into `Some`, even when its value is `null`.
#[allow(clippy::option_option)]
fn present<'de, D, T>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(deserializer).map(Some)
}

impl Settings {
    pub fn apply(&mut self, patch: SettingsPatch) {
        if let Some(locale) = patch.locale {
            self.locale = locale;
        }
        if let Some(show_strip) = patch.show_strip {
            self.show_strip = show_strip;
        }
        if let Some(all) = patch.strip_all_monitors {
            self.strip_all_monitors = all;
        }
        if let Some(notifications) = patch.notifications {
            self.notifications = notifications;
        }
        if let Some(levels) = patch.notify_levels {
            self.notify_levels = levels;
        }
        if let Some(forecast) = patch.notify_forecast {
            self.notify_forecast = forecast;
        }
        if let Some(session) = patch.notify_session {
            self.notify_session = session;
        }
        if let Some(summary) = patch.notify_summary {
            self.notify_summary = summary;
        }
        if let Some(quiet) = patch.quiet_hours {
            // Hours that do not make a span leave the setting as it was.
            if quiet.is_none_or(QuietHours::is_valid) {
                self.quiet_hours = quiet;
            }
        }
        if let Some(muted) = patch.muted_services {
            self.muted_services = clean_muted(muted);
        }
        if let Some(cost) = patch.show_api_cost {
            self.show_api_cost = cost;
        }
        if let Some(share) = patch.share_status {
            self.share_status = share;
        }
        if let Some(allow) = patch.allow_antigravity {
            self.allow_antigravity = allow;
        }
        if let Some(refresh) = patch.refresh {
            self.refresh = refresh;
        }
        if let Some(desktop_card) = patch.desktop_card {
            self.desktop_card = desktop_card;
        }
        if let Some(card_position) = patch.card_position {
            self.card_position = card_position;
        }
        if let Some(shortcut) = patch.shortcut {
            self.shortcut = shortcut;
        }
        if let Some(plan_colors) = patch.plan_colors {
            self.plan_colors = plan_colors;
        }
        if let Some(check_updates) = patch.check_updates {
            self.check_updates = check_updates;
        }
        if let Some(pinned) = patch.pinned {
            // A pin names a provider and a window; anything else is dropped.
            self.pinned = pinned.map(|pins| {
                pins.into_iter()
                    .filter(|pin| pin.len() <= 80 && pin.split_once(':').is_some())
                    .take(6)
                    .collect()
            });
        }
    }
}

/// The muted services worth keeping: short lowercase ids, each once, at most
/// [`MAX_MUTED`]. Anything else is dropped.
fn clean_muted(muted: Vec<String>) -> Vec<String> {
    let mut kept: Vec<String> = Vec::new();
    for id in muted {
        let valid = !id.is_empty()
            && id.len() <= MAX_SERVICE_ID
            && id
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
        if valid && !kept.contains(&id) && kept.len() < MAX_MUTED {
            kept.push(id);
        }
    }
    kept
}

impl Settings {
    /// Holds a file edited by hand to the same bounds as a patch.
    fn sanitized(mut self) -> Self {
        if self.quiet_hours.is_some_and(|quiet| !quiet.is_valid()) {
            self.quiet_hours = None;
        }
        self.muted_services = clean_muted(std::mem::take(&mut self.muted_services));
        self
    }
}

#[derive(Debug)]
pub struct SettingsStore {
    path: PathBuf,
}

impl SettingsStore {
    pub fn new(config_dir: &Path) -> Self {
        Self {
            path: config_dir.join("settings.json"),
        }
    }

    /// A missing or unreadable file yields the defaults; a corrupt one is logged and kept on disk.
    pub fn load(&self) -> Settings {
        match std::fs::read_to_string(&self.path) {
            Ok(text) => serde_json::from_str::<Settings>(&text).map_or_else(
                |error| {
                    log::warn!(
                        "ignoring unreadable settings at {}: {error}",
                        crate::system::log_path(&self.path)
                    );
                    Settings::default()
                },
                Settings::sanitized,
            ),
            Err(_) => Settings::default(),
        }
    }

    /// Writes to a temporary file first, so a crash never leaves half a file behind.
    pub fn save(&self, settings: &Settings) -> std::io::Result<()> {
        if let Some(dir) = self.path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let temporary = self.path.with_extension("json.tmp");
        std::fs::write(&temporary, serde_json::to_vec_pretty(settings)?)?;
        std::fs::rename(&temporary, &self.path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_fields_it_does_not_know() {
        let settings: Settings =
            serde_json::from_str(r#"{"locale": "pl", "futureOption": true}"#).unwrap();
        let saved = serde_json::to_value(&settings).unwrap();
        assert_eq!(saved["locale"], "pl");
        assert_eq!(saved["futureOption"], true);
    }

    #[test]
    fn fills_new_fields_with_defaults_for_older_files() {
        let settings: Settings = serde_json::from_str(r#"{"locale": "pl"}"#).unwrap();
        assert!(settings.show_strip && settings.notifications && settings.notify_forecast);
        assert_eq!(settings.refresh, RefreshMode::Adaptive);
        assert_eq!(settings.notify_levels, NotifyLevels::Standard);
    }

    #[test]
    fn a_patch_touches_only_the_fields_it_names() {
        let mut settings = Settings {
            locale: Some("he".into()),
            refresh: RefreshMode::Every15Minutes,
            ..Settings::default()
        };
        let patch: SettingsPatch = serde_json::from_str(r#"{"notifications": false}"#).unwrap();
        settings.apply(patch);
        assert_eq!(settings.locale.as_deref(), Some("he"));
        assert_eq!(settings.refresh, RefreshMode::Every15Minutes);
        assert!(!settings.notifications);
    }

    #[test]
    fn an_explicit_null_clears_a_nullable_field() {
        let mut settings = Settings {
            locale: Some("he".into()),
            ..Settings::default()
        };
        settings.apply(serde_json::from_str(r#"{"locale": null}"#).unwrap());
        assert_eq!(settings.locale, None);
    }

    #[test]
    fn pins_keep_their_order_and_drop_malformed_entries() {
        let mut settings = Settings::default();
        settings.apply(
            serde_json::from_str(
                r#"{"pinned": ["codex:session", "nonsense", "claude:weekly_all"]}"#,
            )
            .unwrap(),
        );
        assert_eq!(
            settings.pinned,
            Some(vec!["codex:session".into(), "claude:weekly_all".into()])
        );
        let many: Vec<String> = (0..10).map(|n| format!("p:{n}")).collect();
        settings.apply(serde_json::from_value(serde_json::json!({ "pinned": many })).unwrap());
        assert_eq!(settings.pinned.as_ref().map(Vec::len), Some(6));
        settings.apply(serde_json::from_str(r#"{"pinned": null}"#).unwrap());
        assert_eq!(settings.pinned, None);
    }

    #[test]
    fn notification_choices_round_trip_by_name() {
        let mut settings = Settings::default();
        settings.apply(
            serde_json::from_str(r#"{"notifyLevels": "early", "notifyForecast": false}"#).unwrap(),
        );
        assert_eq!(settings.notify_levels, NotifyLevels::Early);
        assert!(!settings.notify_forecast);
        let saved = serde_json::to_value(&settings).unwrap();
        assert_eq!(saved["notifyLevels"], "early");
        assert!(serde_json::from_str::<SettingsPatch>(r#"{"notifyLevels": "often"}"#).is_err());
    }

    #[test]
    fn quiet_hours_take_a_span_and_refuse_the_rest() {
        let mut settings = Settings::default();
        settings.apply(serde_json::from_str(r#"{"quietHours": {"start": 22, "end": 7}}"#).unwrap());
        assert_eq!(settings.quiet_hours, Some(QuietHours { start: 22, end: 7 }));
        settings.apply(serde_json::from_str(r#"{"quietHours": {"start": 8, "end": 8}}"#).unwrap());
        settings.apply(serde_json::from_str(r#"{"quietHours": {"start": 25, "end": 7}}"#).unwrap());
        assert_eq!(settings.quiet_hours, Some(QuietHours { start: 22, end: 7 }));
        settings.apply(serde_json::from_str(r#"{"quietHours": null}"#).unwrap());
        assert_eq!(settings.quiet_hours, None);
    }

    #[test]
    fn muted_services_keep_short_ids_once() {
        let mut settings = Settings::default();
        settings.apply(
            serde_json::from_str(r#"{"mutedServices": ["cursor", "cursor", "../x", "", "codex"]}"#)
                .unwrap(),
        );
        assert_eq!(
            settings.muted_services,
            vec!["cursor".to_owned(), "codex".to_owned()]
        );
        let many: Vec<String> = (0..40).map(|n| format!("s{n}")).collect();
        settings
            .apply(serde_json::from_value(serde_json::json!({ "mutedServices": many })).unwrap());
        assert_eq!(settings.muted_services.len(), MAX_MUTED);
    }

    #[test]
    fn a_file_edited_by_hand_is_held_to_the_same_bounds() {
        let settings: Settings = serde_json::from_str(
            r#"{"quietHours": {"start": 30, "end": 6}, "mutedServices": ["cursor", "Cursor!"]}"#,
        )
        .unwrap();
        let settings = settings.sanitized();
        assert_eq!(settings.quiet_hours, None);
        assert_eq!(settings.muted_services, vec!["cursor".to_owned()]);
    }

    #[test]
    fn new_switches_default_to_quiet_sharing() {
        let settings: Settings = serde_json::from_str("{}").unwrap();
        assert!(settings.notify_session && settings.notify_summary);
        assert!(!settings.show_api_cost && !settings.share_status);
        assert!(
            !settings.allow_antigravity,
            "Antigravity waits for the user's consent"
        );
        assert!(settings.quiet_hours.is_none() && settings.muted_services.is_empty());
    }

    #[test]
    fn rejects_unknown_patch_fields() {
        assert!(serde_json::from_str::<SettingsPatch>(r#"{"lcoale": "pl"}"#).is_err());
    }

    #[test]
    fn round_trips_through_disk() {
        let dir = std::env::temp_dir().join(format!("limvo-settings-{}", std::process::id()));
        let store = SettingsStore::new(&dir);
        let settings = Settings {
            locale: Some("he".into()),
            ..Settings::default()
        };
        store.save(&settings).unwrap();
        assert_eq!(store.load(), settings);
        let _ = std::fs::remove_dir_all(dir);
    }
}
