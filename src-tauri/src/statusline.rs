//! The reading in Claude Code's status line.
//!
//! Claude Code runs a command of the user's choice after each response and
//! shows what it prints under the prompt. With the switch on, that command is
//! `limvo.exe --statusline`: a short run that reads the line the app last
//! worded, colours it and exits, without starting the app or touching the
//! network. The app words the line in the flyout window, where the
//! translations live, and saves it next to its settings whenever a reading
//! changes.
//!
//! Turning the switch on writes one key, `statusLine`, into Claude Code's
//! `settings.json` and keeps every other key as it was, in its order.
//! Limvo never replaces a status line the user set up themselves, and turning
//! the switch off removes only its own.

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The argument that runs Limvo as a status line command.
pub const FLAG: &str = "--statusline";
/// The line saved for the command, next to the app's settings.
const FILE_NAME: &str = "statusline.json";
/// A line older than this was left by an app that stopped without saying so.
const STALE_AFTER_MS: i64 = 45 * 60_000;
/// Claude Code sends its session on stdin and waits for the line; never keep it waiting.
const STDIN_WAIT: Duration = Duration::from_millis(400);
/// Bounds on what is saved, whatever the interface hands over.
const MAX_ACCOUNTS: usize = 16;
const MAX_SEGMENTS: usize = 12;
const MAX_TEXT_CHARS: usize = 160;

/// How a part of the line is coloured.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tone {
    Normal,
    Good,
    Warning,
    Critical,
    Muted,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Segment {
    pub text: String,
    pub tone: Tone,
}

/// The line of one account, as the flyout words it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Line {
    pub provider_id: String,
    pub segments: Vec<Segment>,
}

/// What the command reads.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct StatusFile {
    /// RFC 3339.
    written_at: String,
    /// The app quit; the line says so instead of showing an old reading.
    #[serde(default)]
    stopped: bool,
    /// Shown, dimmed, when there is no current reading.
    paused: String,
    accounts: Vec<Account>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Account {
    /// The Claude Code folder whose sessions this line belongs to.
    folder: Option<String>,
    segments: Vec<Segment>,
}

fn file_path(config_dir: &Path) -> PathBuf {
    config_dir.join(FILE_NAME)
}

/// Saves the lines of the Claude accounts. `folders` gives each account's
/// Claude Code folder, so a session in an extra account's folder shows that
/// account. Written only while the status line is on, so an app that is not
/// asked to leaves no file behind.
pub fn publish(
    config_dir: &Path,
    lines: Vec<Line>,
    paused: &str,
    folder_of: impl Fn(&str) -> Option<PathBuf>,
) -> std::io::Result<()> {
    let accounts = lines
        .into_iter()
        .take(MAX_ACCOUNTS)
        .map(|line| Account {
            folder: folder_of(&line.provider_id)
                .map(|folder| folder.to_string_lossy().into_owned()),
            segments: line
                .segments
                .into_iter()
                .take(MAX_SEGMENTS)
                .map(|segment| Segment {
                    text: bounded(&segment.text),
                    tone: segment.tone,
                })
                .collect(),
        })
        .collect();
    let file = StatusFile {
        written_at: jiff::Timestamp::now().to_string(),
        stopped: false,
        paused: bounded(paused),
        accounts,
    };
    write_atomically(&file_path(config_dir), &serde_json::to_vec(&file)?)
}

/// Removes the saved line, when the status line is turned off: nothing of it
/// (account folders, the last reading) stays behind.
pub fn forget(config_dir: &Path) {
    match fs::remove_file(file_path(config_dir)) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => log::warn!("the saved status line could not be removed: {error}"),
    }
}

/// Marks the saved line as stopped when the app quits.
pub fn mark_stopped(config_dir: &Path) {
    let path = file_path(config_dir);
    let Some(mut file) = read_file(&path) else {
        return;
    };
    file.stopped = true;
    if let Ok(bytes) = serde_json::to_vec(&file) {
        let _ = write_atomically(&path, &bytes);
    }
}

fn read_file(path: &Path) -> Option<StatusFile> {
    serde_json::from_slice(&fs::read(path).ok()?).ok()
}

/// The status line command: prints the line for the session Claude Code
/// describes on stdin and exits. Always succeeds, since Claude Code shows
/// nothing at all for a command that fails.
pub fn run(config_dir: &Path) -> i32 {
    let session = read_stdin();
    let folder = session.as_deref().and_then(session_folder);
    if let Some(file) = read_file(&file_path(config_dir)) {
        let now = jiff::Timestamp::now().as_millisecond();
        let line = render(&file, folder.as_deref(), now);
        if !line.is_empty() {
            println!("{line}");
        }
    }
    0
}

fn read_stdin() -> Option<String> {
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        let mut text = String::new();
        let _ = std::io::stdin().take(1 << 20).read_to_string(&mut text);
        let _ = sender.send(text);
    });
    receiver.recv_timeout(STDIN_WAIT).ok()
}

#[derive(Deserialize)]
struct Session {
    transcript_path: Option<String>,
}

/// The Claude Code folder of the session: the transcript lives at
/// `<folder>/projects/<project>/<session>.jsonl`.
fn session_folder(stdin: &str) -> Option<String> {
    let session: Session = serde_json::from_str(stdin).ok()?;
    let transcript = PathBuf::from(session.transcript_path?);
    let projects = transcript
        .ancestors()
        .find(|ancestor| ancestor.file_name().is_some_and(|name| name == "projects"))?;
    Some(projects.parent()?.to_string_lossy().into_owned())
}

fn render(file: &StatusFile, folder: Option<&str>, now_ms: i64) -> String {
    let written = file
        .written_at
        .parse::<jiff::Timestamp>()
        .map_or(0, jiff::Timestamp::as_millisecond);
    let same = |a: &str, b: &str| normalize(a) == normalize(b);
    // A session of a folder Limvo does not know (an account removed since)
    // shows nothing rather than another account's reading. Without a session
    // to go by, the first account is the main one.
    let account = match folder {
        Some(folder) => file.accounts.iter().find(|account| {
            account
                .folder
                .as_deref()
                .is_some_and(|own| same(own, folder))
        }),
        None => file.accounts.first(),
    };
    let Some(account) = account else {
        return String::new();
    };
    if file.stopped || now_ms - written > STALE_AFTER_MS {
        return paint(&file.paused, Tone::Muted);
    }
    let separator = paint(" · ", Tone::Muted);
    account
        .segments
        .iter()
        .filter(|segment| !segment.text.is_empty())
        .map(|segment| paint(&segment.text, segment.tone))
        .collect::<Vec<_>>()
        .join(&separator)
}

fn normalize(path: &str) -> String {
    path.trim_end_matches(['\\', '/'])
        .replace('/', "\\")
        .to_lowercase()
}

/// ANSI colours, which Claude Code shows as they are.
fn paint(text: &str, tone: Tone) -> String {
    let code = match tone {
        Tone::Normal => return clean(text),
        Tone::Good => "32",
        Tone::Warning => "33",
        Tone::Critical => "31",
        Tone::Muted => "2",
    };
    format!("\x1b[{code}m{}\x1b[0m", clean(text))
}

/// Printable text of at most `MAX_TEXT_CHARS` characters.
fn bounded(text: &str) -> String {
    clean(text).chars().take(MAX_TEXT_CHARS).collect()
}

/// The saved text is the app's own, but a control character in it could
/// still steer the terminal, and an invisible direction mark could make it
/// show something other than what it says; only plain text goes out.
fn clean(text: &str) -> String {
    text.chars()
        .filter(|&c| !c.is_control() && !is_direction_mark(c))
        .collect()
}

fn is_direction_mark(c: char) -> bool {
    matches!(c, '\u{061C}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}')
}

/// Where Limvo stands in a Claude Code folder's settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum InstallState {
    /// No status line.
    Off,
    /// Limvo's status line.
    On,
    /// A status line the user set up; Limvo leaves it alone.
    Other,
    /// The settings file is not JSON Limvo can safely rewrite.
    Unreadable,
    /// Limvo's own path holds characters a shell could read as a command,
    /// so it will not write one.
    UnsafePath,
    /// No Claude Code folder on this computer.
    Unavailable,
}

const SETTINGS: &str = "settings.json";
const KEY: &str = "statusLine";

pub fn state(claude_folder: &Path) -> InstallState {
    if !claude_folder.is_dir() {
        return InstallState::Unavailable;
    }
    match read_settings(claude_folder) {
        Err(()) => InstallState::Unreadable,
        Ok((settings, _)) => match settings.get(KEY) {
            None | Some(Value::Null) => InstallState::Off,
            Some(value) if is_ours(value) => InstallState::On,
            Some(_) => InstallState::Other,
        },
    }
}

/// Turns Limvo's status line on or off and returns the new state. Refuses,
/// returning the state as it is, to replace someone else's status line or
/// to rewrite a file it cannot read.
pub fn set(claude_folder: &Path, enabled: bool, command: &str) -> std::io::Result<InstallState> {
    let current = state(claude_folder);
    match (current, enabled) {
        // Turning on again rewrites the command, in case Limvo moved.
        (InstallState::Off | InstallState::On, true) | (InstallState::On, false) => {}
        _ => return Ok(current),
    }
    let Ok((mut settings, style)) = read_settings(claude_folder) else {
        return Ok(InstallState::Unreadable);
    };
    if enabled {
        settings.insert(
            KEY.into(),
            serde_json::json!({ "type": "command", "command": command, "padding": 0 }),
        );
    } else {
        settings.shift_remove(KEY);
    }
    let text = style.write(&settings)?;
    write_atomically(&settings_target(claude_folder), text.as_bytes())?;
    Ok(state(claude_folder))
}

/// How the settings file was laid out, so a rewrite looks like the original.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Style {
    indent: String,
    crlf: bool,
    trailing_newline: bool,
}

impl Default for Style {
    /// Claude Code's own: two spaces, LF, a final newline.
    fn default() -> Self {
        Self {
            indent: "  ".into(),
            crlf: false,
            trailing_newline: true,
        }
    }
}

impl Style {
    fn of(text: &str) -> Self {
        let indent = text
            .lines()
            .skip(1)
            .map(|line| &line[..line.len() - line.trim_start().len()])
            .find(|indent| !indent.is_empty())
            .unwrap_or("  ")
            .to_owned();
        Self {
            indent,
            crlf: text.contains("\r\n"),
            trailing_newline: text.ends_with('\n'),
        }
    }

    fn write(&self, settings: &serde_json::Map<String, Value>) -> std::io::Result<String> {
        let mut bytes = Vec::new();
        let formatter = serde_json::ser::PrettyFormatter::with_indent(self.indent.as_bytes());
        let mut serializer = serde_json::Serializer::with_formatter(&mut bytes, formatter);
        serde::Serialize::serialize(settings, &mut serializer)?;
        let mut text = String::from_utf8(bytes).map_err(std::io::Error::other)?;
        if self.trailing_newline {
            text.push('\n');
        }
        Ok(if self.crlf {
            text.replace('\n', "\r\n")
        } else {
            text
        })
    }
}

/// The file to replace: the settings file, or what it links to when it is a
/// link (dotfiles kept elsewhere), so the link survives.
fn settings_target(claude_folder: &Path) -> PathBuf {
    let path = claude_folder.join(SETTINGS);
    let is_link = fs::symlink_metadata(&path).is_ok_and(|meta| meta.file_type().is_symlink());
    if is_link {
        fs::canonicalize(&path).unwrap_or(path)
    } else {
        path
    }
}

/// Points Limvo's status line at `command` when it names another program,
/// as after moving from the installer to the Store version. Returns whether
/// it changed anything; a folder without Limvo's status line is left alone.
pub fn refresh(claude_folder: &Path, command: &str) -> std::io::Result<bool> {
    let Ok((settings, _)) = read_settings(claude_folder) else {
        return Ok(false);
    };
    match settings.get(KEY) {
        Some(value)
            if is_ours(value) && value.get("command").and_then(Value::as_str) != Some(command) =>
        {
            set(claude_folder, true, command)?;
            Ok(true)
        }
        _ => Ok(false),
    }
}

/// The settings as an ordered map and the file's layout. A missing file is an empty one.
fn read_settings(claude_folder: &Path) -> Result<(serde_json::Map<String, Value>, Style), ()> {
    match fs::read_to_string(claude_folder.join(SETTINGS)) {
        Ok(text) if text.trim().is_empty() => Ok((serde_json::Map::new(), Style::default())),
        Ok(text) => match serde_json::from_str::<Value>(&text) {
            Ok(Value::Object(map)) => Ok((map, Style::of(&text))),
            _ => Err(()),
        },
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            Ok((serde_json::Map::new(), Style::default()))
        }
        Err(_) => Err(()),
    }
}

/// Whether a status line is exactly the one Limvo writes: `limvo.exe`, by a
/// plain or quoted path, followed by the flag and nothing else. A script of
/// the user's own that calls Limvo (a pipe, another argument, a wrapper) is
/// theirs, and Limvo never rewrites or removes it.
fn is_ours(value: &Value) -> bool {
    let Some(command) = value.get("command").and_then(Value::as_str) else {
        return false;
    };
    let Some(program) = command.strip_suffix(&format!(" {FLAG}")) else {
        return false;
    };
    // Only a command Limvo could have written: anything else in the path
    // belongs to a command of the user's own.
    let path = match program.strip_prefix('"') {
        Some(rest) => match rest.strip_suffix('"') {
            Some(inner) if quotable(inner) => inner,
            _ => return false,
        },
        None if plain(program) => program,
        None => return false,
    };
    path.rsplit(['/', '\\'])
        .next()
        .is_some_and(|name| name.eq_ignore_ascii_case("limvo.exe"))
}

/// A path that needs no quoting in either shell.
fn plain(path: &str) -> bool {
    path.chars()
        .all(|c| c.is_alphanumeric() || "/:._-+~".contains(c))
}

/// A path that is safe in double quotes in either shell.
fn quotable(path: &str) -> bool {
    path.chars()
        .all(|c| c.is_alphanumeric() || "/:._-+~ ()".contains(c))
}

/// The command Claude Code runs, or `None` when Limvo's path cannot be
/// written safely. Claude Code on Windows runs it in Git Bash, or in
/// PowerShell without it, so the command must not let either shell read part
/// of the path as code: a folder named with `$`, a backtick, `&`, `;` or a
/// quote would. The path uses forward slashes and only letters, digits and
/// `/:._-+~`; where it holds anything else, its short 8.3 form is tried, and a
/// path that still has a space or parentheses is put in double quotes, where
/// neither shell reads them. Anything else is refused.
pub fn command_for(exe: &Path) -> Option<String> {
    let mut path = exe.to_string_lossy().replace('\\', "/");
    if !plain(&path) {
        path = short_path(exe).to_string_lossy().replace('\\', "/");
    }
    if plain(&path) {
        Some(format!("{path} {FLAG}"))
    } else if quotable(&path) {
        Some(format!("\"{path}\" {FLAG}"))
    } else {
        None
    }
}

/// The short 8.3 form of a path, where the volume keeps one.
#[cfg(windows)]
fn short_path(path: &Path) -> PathBuf {
    use std::os::windows::ffi::{OsStrExt, OsStringExt};
    use windows::Win32::Storage::FileSystem::GetShortPathNameW;
    use windows::core::PCWSTR;

    let wide: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
    let mut buffer = vec![0u16; 1024];
    // SAFETY: `wide` is a NUL-terminated string and `buffer` is writable for its length.
    let written = unsafe { GetShortPathNameW(PCWSTR(wide.as_ptr()), Some(&mut buffer)) };
    let written = usize::try_from(written).unwrap_or(0);
    if written == 0 || written >= buffer.len() {
        return path.to_path_buf();
    }
    PathBuf::from(std::ffi::OsString::from_wide(&buffer[..written]))
}

#[cfg(not(windows))]
fn short_path(path: &Path) -> PathBuf {
    path.to_path_buf()
}

/// Writes to a temporary file beside `path` and moves it into place, so a
/// reader never sees half a file.
pub(crate) fn write_atomically(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let temporary = path.with_extension("limvo-tmp");
    // A copy of settings that may hold secrets is never left behind.
    fs::write(&temporary, bytes)
        .and_then(|()| fs::rename(&temporary, path))
        .inspect_err(|_| {
            let _ = fs::remove_file(&temporary);
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TempDir(PathBuf);

    impl TempDir {
        fn new(name: &str) -> Self {
            let nanos = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|since| since.as_nanos())
                .unwrap_or_default();
            let path = std::env::temp_dir().join(format!(
                "limvo-statusline-{name}-{}-{nanos}",
                std::process::id()
            ));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    const COMMAND: &str = "C:/Users/me/AppData/Local/Limvo/limvo.exe --statusline";

    fn segment(text: &str, tone: Tone) -> Segment {
        Segment {
            text: text.into(),
            tone,
        }
    }

    fn file(written_at: &str, stopped: bool) -> StatusFile {
        StatusFile {
            written_at: written_at.into(),
            stopped,
            paused: "Limvo is not running".into(),
            accounts: vec![
                Account {
                    folder: Some(r"C:\Users\me\.claude".into()),
                    segments: vec![
                        segment("Claude 90%", Tone::Warning),
                        segment("Running hot", Tone::Critical),
                        segment("", Tone::Muted),
                    ],
                },
                Account {
                    folder: Some(r"D:\work-claude".into()),
                    segments: vec![segment("Work 12%", Tone::Normal)],
                },
            ],
        }
    }

    fn ms(at: &str) -> i64 {
        at.parse::<jiff::Timestamp>().unwrap().as_millisecond()
    }

    #[test]
    fn paints_the_line_of_the_session_account() {
        let now = ms("2026-11-29T12:05:00Z");
        let line = render(
            &file("2026-11-29T12:00:00Z", false),
            Some("d:/work-claude/"),
            now,
        );
        assert_eq!(line, "Work 12%");
        let unknown = render(
            &file("2026-11-29T12:00:00Z", false),
            Some(r"E:\removed"),
            now,
        );
        assert_eq!(unknown, "", "never another account's reading");
        let line = render(&file("2026-11-29T12:00:00Z", false), None, now);
        assert_eq!(
            line,
            "\x1b[33mClaude 90%\x1b[0m\x1b[2m · \x1b[0m\x1b[31mRunning hot\x1b[0m"
        );
    }

    #[test]
    fn says_so_when_the_app_stopped_or_went_quiet() {
        let stopped = render(
            &file("2026-11-29T12:00:00Z", true),
            None,
            ms("2026-11-29T12:01:00Z"),
        );
        assert_eq!(stopped, "\x1b[2mLimvo is not running\x1b[0m");
        let quiet = render(
            &file("2026-11-29T10:00:00Z", false),
            None,
            ms("2026-11-29T12:00:00Z"),
        );
        assert_eq!(quiet, "\x1b[2mLimvo is not running\x1b[0m");
    }

    #[test]
    fn strips_control_characters() {
        assert_eq!(paint("a\x1b]0;x\x07b", Tone::Normal), "a]0;xb");
    }

    #[test]
    fn finds_the_claude_folder_of_a_session() {
        let stdin = r#"{"transcript_path":"C:\\Users\\me\\.claude\\projects\\C--work-shop\\abc.jsonl","model":{"id":"x"}}"#;
        assert_eq!(
            session_folder(stdin).as_deref(),
            Some(r"C:\Users\me\.claude")
        );
        assert_eq!(session_folder("{}"), None);
        assert_eq!(session_folder("not json"), None);
    }

    #[test]
    fn installs_beside_the_other_settings_and_keeps_their_order() {
        let dir = TempDir::new("install");
        let original = "{\n  \"permissions\": {\n    \"allow\": []\n  },\n  \"model\": \"opus\",\n  \"theme\": \"dark\"\n}\n";
        fs::write(dir.0.join(SETTINGS), original).unwrap();
        assert_eq!(state(&dir.0), InstallState::Off);

        assert_eq!(set(&dir.0, true, COMMAND).unwrap(), InstallState::On);
        let text = fs::read_to_string(dir.0.join(SETTINGS)).unwrap();
        let keys: Vec<String> = serde_json::from_str::<serde_json::Map<String, Value>>(&text)
            .unwrap()
            .keys()
            .cloned()
            .collect();
        assert_eq!(keys, ["permissions", "model", "theme", "statusLine"]);
        assert!(text.ends_with("}\n"));

        assert_eq!(set(&dir.0, false, COMMAND).unwrap(), InstallState::Off);
        assert_eq!(fs::read_to_string(dir.0.join(SETTINGS)).unwrap(), original);
    }

    #[test]
    fn keeps_the_layout_of_the_file() {
        let dir = TempDir::new("layout");
        let original = "{\r\n\t\"model\": \"opus\",\r\n\t\"theme\": \"dark\"\r\n}";
        fs::write(dir.0.join(SETTINGS), original).unwrap();
        assert_eq!(set(&dir.0, true, COMMAND).unwrap(), InstallState::On);
        let text = fs::read_to_string(dir.0.join(SETTINGS)).unwrap();
        assert!(
            text.contains("\r\n\t\"statusLine\": {\r\n\t\t\"type\""),
            "{text:?}"
        );
        assert_eq!(set(&dir.0, false, COMMAND).unwrap(), InstallState::Off);
        assert_eq!(fs::read_to_string(dir.0.join(SETTINGS)).unwrap(), original);
    }

    #[test]
    fn follows_limvo_to_its_new_place() {
        let dir = TempDir::new("refresh");
        let moved = "C:/Users/me/AppData/Local/Microsoft/WindowsApps/limvo.exe --statusline";
        assert!(
            !refresh(&dir.0, moved).unwrap(),
            "nothing to refresh without a status line"
        );
        set(&dir.0, true, COMMAND).unwrap();
        assert!(!refresh(&dir.0, COMMAND).unwrap(), "already current");
        assert!(refresh(&dir.0, moved).unwrap());
        let text = fs::read_to_string(dir.0.join(SETTINGS)).unwrap();
        assert!(text.contains("WindowsApps/limvo.exe"));

        let other = TempDir::new("refresh-other");
        let own = r#"{"statusLine":{"type":"command","command":"~/.claude/statusline.sh"}}"#;
        fs::write(other.0.join(SETTINGS), own).unwrap();
        assert!(!refresh(&other.0, moved).unwrap());
        assert_eq!(fs::read_to_string(other.0.join(SETTINGS)).unwrap(), own);
    }

    #[test]
    fn knows_its_own_status_line_exactly() {
        let ours = |command: &str| is_ours(&serde_json::json!({ "command": command }));
        assert!(ours(COMMAND));
        assert!(ours(
            "\"C:/Program Files (x86)/Limvo/limvo.exe\" --statusline"
        ));
        assert!(ours(
            "C:/Users/me/AppData/Local/Microsoft/WindowsApps/LIMVO.EXE --statusline"
        ));
        // Scripts of the user's own that happen to call Limvo stay theirs.
        assert!(!ours("C:/tools/limvo.exe --statusline | tee log"));
        assert!(!ours("bash -c 'limvo.exe --statusline'"));
        assert!(!ours("C:/tools/my-limvo-wrapper.sh --statusline"));
        assert!(!ours("C:/tools/limvo.exe --statusline --extra"));
        assert!(!ours("~/.claude/statusline.sh"));
        assert!(!ours("C:/x;calc;/limvo.exe --statusline"));
        assert!(!ours("\"$(calc)/limvo.exe\" --statusline"));
    }

    /// Turns the status line on and off in a copy of a real Claude Code
    /// settings file named by `LIMVO_SETTINGS_COPY` and checks it comes back
    /// byte for byte. It never touches the original.
    #[test]
    #[ignore = "reads a settings file of this computer"]
    fn real_settings_round_trip() {
        let Ok(source) = std::env::var("LIMVO_SETTINGS_COPY") else {
            return;
        };
        let original = fs::read(&source).unwrap();
        let dir = TempDir::new("real-settings");
        fs::write(dir.0.join(SETTINGS), &original).unwrap();
        assert_eq!(state(&dir.0), InstallState::Off);
        assert_eq!(set(&dir.0, true, COMMAND).unwrap(), InstallState::On);
        let on: serde_json::Map<String, Value> =
            serde_json::from_slice(&fs::read(dir.0.join(SETTINGS)).unwrap()).unwrap();
        let before: serde_json::Map<String, Value> = serde_json::from_slice(&original).unwrap();
        for (key, value) in &before {
            assert_eq!(on.get(key), Some(value), "{key} changed");
        }
        assert_eq!(set(&dir.0, false, COMMAND).unwrap(), InstallState::Off);
        assert!(
            fs::read(dir.0.join(SETTINGS)).unwrap() == original,
            "not byte for byte"
        );
        assert!(!dir.0.join("settings.limvo-tmp").exists());
        println!("round trip ok, {} keys kept", before.len());
    }

    #[test]
    fn never_replaces_a_status_line_of_the_users_own() {
        let dir = TempDir::new("other");
        let original = r#"{"statusLine":{"type":"command","command":"~/.claude/statusline.sh"}}"#;
        fs::write(dir.0.join(SETTINGS), original).unwrap();
        assert_eq!(set(&dir.0, true, COMMAND).unwrap(), InstallState::Other);
        assert_eq!(set(&dir.0, false, COMMAND).unwrap(), InstallState::Other);
        assert_eq!(fs::read_to_string(dir.0.join(SETTINGS)).unwrap(), original);
    }

    #[test]
    fn leaves_a_file_it_cannot_read_alone() {
        let dir = TempDir::new("unreadable");
        let original = "{ // a comment\n \"model\": \"opus\" }";
        fs::write(dir.0.join(SETTINGS), original).unwrap();
        assert_eq!(
            set(&dir.0, true, COMMAND).unwrap(),
            InstallState::Unreadable
        );
        assert_eq!(fs::read_to_string(dir.0.join(SETTINGS)).unwrap(), original);
    }

    #[test]
    fn creates_the_settings_file_when_there_is_none() {
        let dir = TempDir::new("missing");
        assert_eq!(set(&dir.0, true, COMMAND).unwrap(), InstallState::On);
        assert_eq!(
            state(&dir.0.join("nowhere")),
            InstallState::Unavailable,
            "a folder that does not exist is not Claude Code's"
        );
    }

    #[test]
    fn writes_a_command_both_shells_run() {
        assert_eq!(
            command_for(Path::new(r"C:\Users\me\AppData\Local\Limvo\limvo.exe")).as_deref(),
            Some("C:/Users/me/AppData/Local/Limvo/limvo.exe --statusline")
        );
        assert_eq!(
            command_for(Path::new(r"C:\Users\Jürgen\AppData\Local\Limvo\limvo.exe")).as_deref(),
            Some("C:/Users/Jürgen/AppData/Local/Limvo/limvo.exe --statusline")
        );
    }

    #[test]
    fn never_writes_a_path_a_shell_would_run_as_code() {
        // Folders that do not exist have no short form to fall back on.
        for name in [
            "a$(calc)b",
            "a`calc`b",
            "a&calc",
            "a;calc",
            "a'b",
            "a\"b",
            "a%PATH%b",
        ] {
            let exe = PathBuf::from(format!(r"Z:\nowhere\{name}\limvo.exe"));
            assert_eq!(command_for(&exe), None, "{name}");
        }
        assert_eq!(
            command_for(Path::new(r"Z:\nowhere\Program Files (x86)\limvo.exe")).as_deref(),
            Some("\"Z:/nowhere/Program Files (x86)/limvo.exe\" --statusline")
        );
    }

    #[test]
    fn keeps_direction_marks_and_long_text_out_of_the_line() {
        assert_eq!(clean("50%\u{202E}gnp.exe"), "50%gnp.exe");
        assert_eq!(bounded(&"x".repeat(500)).chars().count(), MAX_TEXT_CHARS);
    }

    #[test]
    fn publishes_and_marks_the_line_stopped() {
        let dir = TempDir::new("publish");
        publish(
            &dir.0,
            vec![Line {
                provider_id: "claude".into(),
                segments: vec![segment("Claude 50%", Tone::Normal)],
            }],
            "paused",
            |id| (id == "claude").then(|| PathBuf::from(r"C:\Users\me\.claude")),
        )
        .unwrap();
        let saved = read_file(&file_path(&dir.0)).unwrap();
        assert_eq!(
            saved.accounts[0].folder.as_deref(),
            Some(r"C:\Users\me\.claude")
        );
        assert!(!saved.stopped);
        mark_stopped(&dir.0);
        assert!(read_file(&file_path(&dir.0)).unwrap().stopped);
        forget(&dir.0);
        assert!(!file_path(&dir.0).exists());
        forget(&dir.0);
    }
}
