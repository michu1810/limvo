//! What the coding tools on this computer logged: which projects the work
//! went into, and at which hours.
//!
//! Claude Code and Codex append a line for every model response to session
//! files in their own folders. Limvo reads four things from those lines: the
//! token counts, the model, the time and the working folder. The rest of each
//! line, the conversation itself, is skipped by the parser and never kept,
//! logged or sent anywhere. The result is a share of the user's own activity
//! on this computer, not a share of the plan limit: chats in the browser or
//! on a phone leave no file here.
//!
//! A Claude Code transcript only grows, so each file is read from where the
//! last pass stopped. A Codex session is small and may be compressed when it
//! closes, so a changed session is read again whole. Either way a response is
//! counted once, by its id, however many lines or files repeat it.

mod claude;
mod codex;
mod names;
mod price;

use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex, PoisonError};
use std::time::{Duration, Instant, UNIX_EPOCH};

use serde::Serialize;

use crate::snapshot::UsageWindow;

/// Where a service's tools keep their session files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    /// The `projects` folder of a Claude Code configuration folder.
    ClaudeCode(PathBuf),
    /// The `sessions` folder of a Codex home.
    Codex(PathBuf),
}

impl Source {
    fn root(&self) -> &Path {
        match self {
            Self::ClaudeCode(root) | Self::Codex(root) => root,
        }
    }

    /// The tool's own folder: the one that holds `projects` or `sessions`.
    pub fn folder(&self) -> Option<PathBuf> {
        self.root().parent().map(Path::to_path_buf)
    }

    fn kind(&self) -> SourceKind {
        match self {
            Self::ClaudeCode(_) => SourceKind::ClaudeCode,
            Self::Codex(_) => SourceKind::Codex,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceKind {
    ClaudeCode,
    Codex,
}

/// Mirrors `LocalUsage` in `src/core/localUsage.ts`.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalUsage {
    pub source: SourceKind,
    /// RFC 3339 start of the period the projects are counted over.
    pub since: String,
    /// Projects by their share of the period's work, largest first.
    pub projects: Vec<ProjectShare>,
    /// The work of each quarter hour since `hours_since` that had any, as a
    /// share of all of it, oldest first.
    pub hours: Vec<HourShare>,
    /// RFC 3339 start of the span the hours cover.
    pub hours_since: String,
    /// The period's work at API list prices, in US dollars. Only for Claude
    /// Code, whose prices are the real ones; Codex is weighted by proportions
    /// whose level means nothing. An estimate: it leaves out discounts and
    /// tools the logs do not price.
    pub api_cost_usd: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectShare {
    /// The project folder's name; empty when the tool recorded none.
    pub name: String,
    /// Share of the period's work, 0 to 100.
    pub share: f64,
    /// The models the project ran on, by their share of its work, largest first.
    pub models: Vec<ModelShare>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelShare {
    pub name: String,
    /// Share of the project's work, 0 to 100.
    pub share: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HourShare {
    /// Unix milliseconds of the start of the quarter hour.
    pub at: i64,
    /// Share of the work in the whole span, 0 to 100.
    pub share: f64,
}

const HOUR_MS: i64 = 3_600_000;
/// Work is told in quarter hours, so the hours of a time zone half or three
/// quarters of an hour off UTC still add up in the interface.
const SLOT_MS: i64 = 15 * 60_000;
const DAY_MS: i64 = 24 * HOUR_MS;
/// The hours cover two weeks, enough to see a habit without old ones.
pub const HOURS_DAYS: i64 = 14;
/// Readings this close together reuse the last pass instead of walking the folders.
const RESCAN_AFTER: Duration = Duration::from_secs(15);
/// Distinct working folders remembered per transcript folder, to find its name.
const MAX_FOLDERS: usize = 16;
/// A line longer than this (a pasted image is a few megabytes) is skipped
/// rather than held in memory: no response line comes near it.
const MAX_LINE_BYTES: u64 = 64 * 1024 * 1024;
/// A Codex session file larger than this, compressed or not, is not read.
const MAX_SESSION_FILE_BYTES: u64 = 64 * 1024 * 1024;

/// The period counted when the main limit has no reset time to measure it by.
pub const DEFAULT_PERIOD_MS: i64 = 7 * DAY_MS;
/// The longest period counted: a monthly allowance.
const MAX_PERIOD_MS: i64 = 31 * DAY_MS;

/// When the current period of `window` began, clamped to a month back.
pub fn period_start(window: &UsageWindow, now_ms: i64) -> Option<i64> {
    let resets_at = window
        .resets_at
        .as_deref()?
        .parse::<jiff::Timestamp>()
        .ok()?;
    let period = i64::try_from(window.period_seconds?)
        .ok()?
        .checked_mul(1000)?;
    let start = resets_at.as_millisecond() - period;
    Some(start.clamp(now_ms - MAX_PERIOD_MS, now_ms))
}

/// Reads the default Claude Code folder once in the background, so the first
/// time the flyout asks, the answer is ready.
pub fn warm(source: Option<Source>) {
    let Some(source) = source else {
        return;
    };
    let spawned = std::thread::Builder::new()
        .name("limvo-sessions".into())
        .spawn(move || {
            let now = jiff::Timestamp::now().as_millisecond();
            read(&source, now - DEFAULT_PERIOD_MS, now);
        });
    if let Err(error) = spawned {
        log::debug!("the session files were not read ahead: {error}");
    }
}

/// One index per folder, kept for the life of the app.
static INDEXES: LazyLock<Mutex<HashMap<PathBuf, Index>>> = LazyLock::new(Mutex::default);

/// The work logged in `source` since `since_ms`, and the hours of the last
/// two weeks. `None` when the folder does not exist.
pub fn read(source: &Source, since_ms: i64, now_ms: i64) -> Option<LocalUsage> {
    if !source.root().is_dir() {
        return None;
    }
    let horizon = since_ms.min(now_ms - HOURS_DAYS * DAY_MS);
    let mut indexes = INDEXES.lock().unwrap_or_else(PoisonError::into_inner);
    let index = indexes.entry(source.root().to_path_buf()).or_default();
    if index.is_stale(horizon) {
        let started = Instant::now();
        index.scan(source, horizon);
        log::debug!(
            "read {} session files in {} ms",
            index.files.len(),
            started.elapsed().as_millis()
        );
    }
    Some(index.summarize(source.kind(), since_ms, now_ms))
}

/// What was read from one file and how far.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct FileState {
    len: u64,
    modified_ms: i64,
    /// Bytes already read: a transcript is read on from here.
    offset: u64,
}

/// One response, filed under its project.
#[derive(Debug, Clone, PartialEq)]
struct Entry {
    at_ms: i64,
    /// The transcript folder (Claude Code) or the project folder (Codex).
    key: String,
    model: String,
    cost: f64,
}

#[derive(Debug, Default)]
struct Index {
    files: HashMap<PathBuf, FileState>,
    /// Responses by id.
    entries: HashMap<String, Entry>,
    /// Working folders seen per key, to name it.
    folders: HashMap<String, Vec<String>>,
    /// Project folders of the working folders seen, found once (Codex).
    roots: HashMap<String, String>,
    /// The oldest instant the entries cover.
    horizon: i64,
    scanned_at: Option<Instant>,
}

impl Index {
    fn is_stale(&self, horizon: i64) -> bool {
        horizon < self.horizon
            || self
                .scanned_at
                .is_none_or(|at| at.elapsed() >= RESCAN_AFTER)
    }

    fn scan(&mut self, source: &Source, horizon: i64) {
        // Asked for older work than was read: start over, since the lines
        // before the old horizon were skipped.
        if horizon < self.horizon {
            *self = Self::default();
        }
        self.horizon = horizon;
        let mut seen = HashSet::new();
        for (path, metadata) in session_files(source.root()) {
            let modified_ms = modified_ms(&metadata);
            if modified_ms < horizon {
                continue;
            }
            seen.insert(path.clone());
            match source {
                Source::ClaudeCode(root) => self.read_transcript(root, &path, &metadata),
                Source::Codex(_) => self.read_session(&path, &metadata),
            }
        }
        self.files.retain(|path, _| seen.contains(path));
        self.entries.retain(|_, entry| entry.at_ms >= horizon);
        self.scanned_at = Some(Instant::now());
    }

    fn read_transcript(&mut self, root: &Path, path: &Path, metadata: &fs::Metadata) {
        let Some(key) = path
            .strip_prefix(root)
            .ok()
            .and_then(|relative| relative.components().next())
            .and_then(|first| first.as_os_str().to_str())
            .map(|first| names::fold_key(first).to_owned())
        else {
            return;
        };
        let len = metadata.len();
        let state = self.files.entry(path.to_path_buf()).or_insert(FileState {
            len: 0,
            modified_ms: 0,
            offset: 0,
        });
        // A file that got shorter was rewritten: read it again from the start.
        if len < state.offset {
            state.offset = 0;
        }
        state.len = len;
        state.modified_ms = modified_ms(metadata);
        if state.offset == len {
            return;
        }
        let mut offset = state.offset;
        let horizon = self.horizon;
        let entries = &mut self.entries;
        let folders = &mut self.folders;
        let result = read_lines_from(path, &mut offset, len, MAX_LINE_BYTES, |line| {
            let Some(response) = claude::parse(line) else {
                return;
            };
            if response.at_ms < horizon {
                return;
            }
            if let Some(cwd) = response.cwd {
                remember(folders.entry(key.clone()).or_default(), cwd);
            }
            keep_largest(
                entries,
                response.id,
                Entry {
                    at_ms: response.at_ms,
                    key: key.clone(),
                    model: response.model,
                    cost: response.cost,
                },
            );
        });
        if let Err(error) = result {
            log::debug!("a transcript could not be read: {error}");
        }
        if let Some(state) = self.files.get_mut(path) {
            state.offset = offset;
        }
    }

    fn read_session(&mut self, path: &Path, metadata: &fs::Metadata) {
        let state = FileState {
            len: metadata.len(),
            modified_ms: modified_ms(metadata),
            offset: metadata.len(),
        };
        if self.files.get(path) == Some(&state) {
            return;
        }
        let Some(file_name) = path.file_name().and_then(|name| name.to_str()) else {
            return;
        };
        let Some(compressed) = session_kind(file_name) else {
            return;
        };
        let name = &file_name[..file_name.len() - if compressed { 10 } else { 6 }];
        if metadata.len() > MAX_SESSION_FILE_BYTES {
            log::debug!("a Codex session too large to read was skipped");
            return;
        }
        let Some(text) = fs::read(path)
            .ok()
            .and_then(|bytes| codex::decode(bytes, compressed))
        else {
            log::debug!("a Codex session could not be read");
            return;
        };
        self.files.insert(path.to_path_buf(), state);
        for response in codex::parse(&text, name) {
            if response.at_ms < self.horizon {
                continue;
            }
            let key = match &response.cwd {
                Some(cwd) => {
                    let root = self
                        .roots
                        .entry(cwd.clone())
                        .or_insert_with(|| project_root(cwd))
                        .clone();
                    remember(self.folders.entry(root.clone()).or_default(), root.clone());
                    root
                }
                None => String::new(),
            };
            keep_largest(
                &mut self.entries,
                response.id,
                Entry {
                    at_ms: response.at_ms,
                    key,
                    model: response.model,
                    cost: response.cost,
                },
            );
        }
    }

    fn summarize(&self, kind: SourceKind, since_ms: i64, now_ms: i64) -> LocalUsage {
        let hours_since = (now_ms - HOURS_DAYS * DAY_MS).div_euclid(HOUR_MS) * HOUR_MS;
        let names = self.project_names(kind);

        // Project -> (total, model -> cost).
        let mut projects: HashMap<&str, (f64, HashMap<&str, f64>)> = HashMap::new();
        let mut hours: HashMap<i64, f64> = HashMap::new();
        for entry in self.entries.values() {
            if entry.at_ms > now_ms {
                continue;
            }
            if entry.at_ms >= since_ms {
                let (group, _) = names
                    .get(&entry.key)
                    .map_or(("", ""), |(group, name)| (group.as_str(), name.as_str()));
                let project = projects.entry(group).or_default();
                project.0 += entry.cost;
                *project.1.entry(entry.model.as_str()).or_default() += entry.cost;
            }
            if entry.at_ms >= hours_since {
                *hours
                    .entry(entry.at_ms.div_euclid(SLOT_MS) * SLOT_MS)
                    .or_default() += entry.cost;
            }
        }

        let display: HashMap<&str, &str> = names
            .values()
            .map(|(group, name)| (group.as_str(), name.as_str()))
            .collect();
        let total: f64 = projects.values().map(|(cost, _)| cost).sum();
        let mut projects: Vec<ProjectShare> = projects
            .into_iter()
            .filter(|(_, (cost, _))| *cost > 0.0)
            .map(|(group, (cost, models))| ProjectShare {
                name: display.get(group).copied().unwrap_or_default().to_owned(),
                share: cost / total * 100.0,
                models: model_shares(&models, cost),
            })
            .collect();
        projects.sort_by(|a, b| {
            b.share
                .total_cmp(&a.share)
                .then_with(|| a.name.cmp(&b.name))
        });

        let hours_total: f64 = hours.values().sum();
        let mut hours: Vec<HourShare> = hours
            .into_iter()
            .filter(|(_, cost)| *cost > 0.0)
            .map(|(at, cost)| HourShare {
                at,
                share: cost / hours_total * 100.0,
            })
            .collect();
        hours.sort_by_key(|hour| hour.at);

        LocalUsage {
            source: kind,
            since: rfc3339(since_ms),
            projects,
            hours,
            hours_since: rfc3339(hours_since),
            api_cost_usd: (kind == SourceKind::ClaudeCode).then_some(total),
        }
    }

    /// Each key's project, as (group, name): keys that stand for the same
    /// folder share a group, and two projects of the same name are told apart
    /// by the folder above them.
    fn project_names(&self, kind: SourceKind) -> HashMap<String, (String, String)> {
        let mut resolved: HashMap<String, (String, String, Option<String>)> = HashMap::new();
        for key in self.entries.values().map(|entry| &entry.key) {
            if resolved.contains_key(key) {
                continue;
            }
            let folders = self.folders.get(key).map(Vec::as_slice).unwrap_or_default();
            let root = match kind {
                SourceKind::ClaudeCode => {
                    names::root_for_key(key, folders.iter().map(String::as_str))
                }
                SourceKind::Codex => (!key.is_empty()).then(|| key.clone()),
            };
            // Without a root, Claude Code shortened a long folder name: name it
            // after the shortest working folder recorded, or the folder name itself.
            let value = root.map_or_else(
                || {
                    let shortest = folders.iter().min_by_key(|folder| folder.len());
                    // Without any, the folder name would spell the whole path:
                    // the interface calls it a project without a folder.
                    let name = shortest.map_or_else(String::new, |folder| {
                        names::base_name(names::fold_worktree(folder)).to_owned()
                    });
                    (key.clone(), name, None)
                },
                |root| {
                    (
                        names::same_path_key(&root),
                        names::base_name(&root).to_owned(),
                        names::parent_name(&root).map(str::to_owned),
                    )
                },
            );
            resolved.insert(key.clone(), value);
        }

        // Count the distinct groups behind each name.
        let mut groups_by_name: HashMap<&str, Vec<&str>> = HashMap::new();
        for (group, name, _) in resolved.values() {
            let groups = groups_by_name.entry(name.as_str()).or_default();
            if !groups.contains(&group.as_str()) {
                groups.push(group);
            }
        }
        let mut by_group: Vec<(&str, String)> = resolved
            .values()
            .map(|(group, name, parent)| {
                let shared = groups_by_name
                    .get(name.as_str())
                    .is_some_and(|groups| groups.len() > 1);
                let name = match parent {
                    Some(parent) if shared => format!("{parent}/{name}"),
                    _ => name.clone(),
                };
                (group.as_str(), name)
            })
            .collect();
        by_group.sort();
        by_group.dedup_by(|a, b| a.0 == b.0);
        // Names still shared (the same folder on two drives) get a number.
        let mut taken: HashSet<String> = HashSet::new();
        let unique: HashMap<&str, String> = by_group
            .into_iter()
            .map(|(group, name)| {
                let mut candidate = name.clone();
                let mut number = 1;
                while taken.contains(&candidate) {
                    number += 1;
                    candidate = format!("{name} ({number})");
                }
                taken.insert(candidate.clone());
                (group, candidate)
            })
            .collect();
        resolved
            .iter()
            .map(|(key, (group, _, _))| {
                let name = unique.get(group.as_str()).cloned().unwrap_or_default();
                (key.clone(), (group.clone(), name))
            })
            .collect()
    }
}

fn model_shares(models: &HashMap<&str, f64>, total: f64) -> Vec<ModelShare> {
    let mut by_name: HashMap<String, f64> = HashMap::new();
    for (model, cost) in models {
        *by_name.entry(price::display_name(model)).or_default() += cost;
    }
    let mut shares: Vec<ModelShare> = by_name
        .into_iter()
        .map(|(name, cost)| ModelShare {
            name,
            share: cost / total * 100.0,
        })
        .collect();
    shares.sort_by(|a, b| {
        b.share
            .total_cmp(&a.share)
            .then_with(|| a.name.cmp(&b.name))
    });
    shares
}

/// Keeps the larger count of a response that appears more than once.
fn keep_largest(entries: &mut HashMap<String, Entry>, id: String, entry: Entry) {
    match entries.get_mut(&id) {
        Some(existing) if existing.cost >= entry.cost => {}
        Some(existing) => *existing = entry,
        None => {
            entries.insert(id, entry);
        }
    }
}

fn remember(folders: &mut Vec<String>, folder: String) {
    if folders.len() < MAX_FOLDERS && !folders.contains(&folder) {
        folders.push(folder);
    }
}

/// The repository a working folder belongs to: the nearest folder above it
/// with a `.git`, or the folder itself. Codex records where it was started,
/// which can be any subfolder of the project.
fn project_root(cwd: &str) -> String {
    let path = Path::new(names::fold_worktree(cwd));
    // A network path is never looked at: checking it for `.git` would make
    // Windows reach the server, with the user's credentials, because of a
    // line in a log file.
    if is_network_path(cwd) {
        return path.to_string_lossy().into_owned();
    }
    path.ancestors()
        .take(12)
        .find(|candidate| candidate.join(".git").exists())
        .unwrap_or(path)
        .to_string_lossy()
        .into_owned()
}

/// Whether `path` names a share on another computer (`\\server\share`,
/// `//server/share`, `\\?\UNC\...`) rather than a local drive.
fn is_network_path(path: &str) -> bool {
    let unified = path.replace('/', "\\");
    // The long and the NT forms (`\\?\`, `\??\`) are local only with a
    // drive letter; `\\?\UNC\...` and anything else after them is not.
    for prefix in ["\\\\?\\", "\\??\\"] {
        if let Some(rest) = unified.strip_prefix(prefix) {
            return rest.as_bytes().get(1).is_none_or(|c| *c != b':');
        }
    }
    unified.starts_with("\\\\")
}

/// Calls `on_line` with every complete line between `offset` and `len`, and
/// moves `offset` past it. A line still being written, without its newline,
/// is left for the next pass. A line longer than `max_line` is skipped
/// without being held in memory.
fn read_lines_from(
    path: &Path,
    offset: &mut u64,
    len: u64,
    max_line: u64,
    mut on_line: impl FnMut(&[u8]),
) -> std::io::Result<()> {
    let mut file = File::open(path)?;
    file.seek(SeekFrom::Start(*offset))?;
    let mut reader = BufReader::with_capacity(1 << 20, file.take(len - *offset));
    let mut line = Vec::new();
    loop {
        line.clear();
        let read = (&mut reader).take(max_line).read_until(b'\n', &mut line)?;
        if read == 0 {
            return Ok(());
        }
        if line.last() != Some(&b'\n') {
            if (read as u64) < max_line {
                return Ok(());
            }
            match skip_line(&mut reader)? {
                Some(rest) => {
                    *offset += read as u64 + rest;
                    continue;
                }
                None => return Ok(()),
            }
        }
        let text = line.strip_suffix(b"\n").unwrap_or(&line);
        on_line(text.strip_suffix(b"\r").unwrap_or(text));
        *offset += read as u64;
    }
}

/// Reads past the rest of a line without keeping it. The bytes up to and
/// including its newline, or `None` when the file ends first (the line is
/// still being written).
fn skip_line(reader: &mut impl BufRead) -> std::io::Result<Option<u64>> {
    let mut skipped = 0u64;
    loop {
        let buffer = reader.fill_buf()?;
        if buffer.is_empty() {
            return Ok(None);
        }
        if let Some(at) = memchr::memchr(b'\n', buffer) {
            reader.consume(at + 1);
            return Ok(Some(skipped + at as u64 + 1));
        }
        let length = buffer.len();
        reader.consume(length);
        skipped += length as u64;
    }
}

/// Every `.jsonl` and `.jsonl.zst` file under `root`, with its metadata.
fn session_files(root: &Path) -> Vec<(PathBuf, fs::Metadata)> {
    let mut found = Vec::new();
    let mut pending = vec![(root.to_path_buf(), 0)];
    while let Some((dir, depth)) = pending.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let Ok(file_type) = entry.file_type() else {
                continue;
            };
            let path = entry.path();
            if file_type.is_dir() && depth < 6 {
                pending.push((path, depth + 1));
            } else if file_type.is_file()
                && path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .and_then(session_kind)
                    .is_some()
                && let Ok(metadata) = entry.metadata()
            {
                found.push((path, metadata));
            }
        }
    }
    found
}

/// Whether a file is a session file, and if so whether it is compressed.
fn session_kind(file_name: &str) -> Option<bool> {
    let path = Path::new(file_name);
    let is = |ext: &str| {
        path.extension()
            .is_some_and(|found| found.eq_ignore_ascii_case(ext))
    };
    if is("jsonl") {
        Some(false)
    } else if is("zst") {
        let stem = Path::new(path.file_stem()?);
        stem.extension()
            .is_some_and(|found| found.eq_ignore_ascii_case("jsonl"))
            .then_some(true)
    } else {
        None
    }
}

fn modified_ms(metadata: &fs::Metadata) -> i64 {
    metadata
        .modified()
        .ok()
        .and_then(|modified| modified.duration_since(UNIX_EPOCH).ok())
        .and_then(|since| i64::try_from(since.as_millis()).ok())
        .unwrap_or(0)
}

fn rfc3339(ms: i64) -> String {
    jiff::Timestamp::from_millisecond(ms).map_or_else(|_| String::new(), |at| at.to_string())
}

#[cfg(test)]
mod tests;
