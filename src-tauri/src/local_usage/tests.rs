use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};

use super::*;

/// A folder of its own under the system temp folder, removed afterwards.
struct TempDir(PathBuf);

impl TempDir {
    fn new(name: &str) -> Self {
        let nanos = std::time::SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|since| since.as_nanos())
            .unwrap_or_default();
        let path =
            std::env::temp_dir().join(format!("limvo-test-{name}-{}-{nanos}", std::process::id()));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

const NOW: &str = "2026-11-29T12:00:00Z";

fn ms(at: &str) -> i64 {
    at.parse::<jiff::Timestamp>().unwrap().as_millisecond()
}

/// One assistant line of a Claude Code transcript.
fn response(id: &str, at: &str, cwd: &str, model: &str, output: u64) -> String {
    let cwd = cwd.replace('\\', "\\\\");
    format!(
        r#"{{"type":"assistant","timestamp":"{at}","cwd":"{cwd}","requestId":"r-{id}","message":{{"model":"{model}","id":"{id}","usage":{{"input_tokens":0,"output_tokens":{output},"cache_creation_input_tokens":0,"cache_read_input_tokens":0}}}}}}"#
    )
}

fn append(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .unwrap();
    file.write_all(text.as_bytes()).unwrap();
}

fn scan(index: &mut Index, source: &Source, since: &str) -> LocalUsage {
    index.scan(source, ms(since).min(ms(NOW) - HOURS_DAYS * DAY_MS));
    index.summarize(source.kind(), ms(since), ms(NOW))
}

fn shares(usage: &LocalUsage) -> Vec<(String, i64)> {
    usage
        .projects
        .iter()
        .map(|project| {
            #[allow(clippy::cast_possible_truncation)]
            (project.name.clone(), project.share.round() as i64)
        })
        .collect()
}

#[test]
fn shares_work_between_projects_and_counts_each_response_once() {
    let dir = TempDir::new("shares");
    let shop = dir.0.join(r"C--work-shop").join("s1.jsonl");
    let blog = dir.0.join(r"C--work-blog").join("s2.jsonl");
    append(
        &shop,
        &format!(
            "{}\n{}\n{}\n",
            response(
                "m1",
                "2026-11-28T10:00:00Z",
                r"C:\work\shop",
                "claude-opus-5-5",
                100_000
            ),
            // The same response on a second line, with its final count.
            response(
                "m1",
                "2026-11-28T10:00:00Z",
                r"C:\work\shop",
                "claude-opus-5-5",
                300_000
            ),
            response(
                "m2",
                "2026-11-28T11:00:00Z",
                r"C:\work\shop\api",
                "claude-opus-5-5",
                300_000
            ),
        ),
    );
    append(
        &blog,
        &format!(
            "{}\n",
            response(
                "m3",
                "2026-11-28T12:00:00Z",
                r"C:\work\blog",
                "claude-opus-5-5",
                200_000
            )
        ),
    );
    let source = Source::ClaudeCode(dir.0.clone());
    let usage = scan(&mut Index::default(), &source, "2026-11-23T00:00:00Z");
    assert_eq!(shares(&usage), [("shop".into(), 75), ("blog".into(), 25)]);
    assert_eq!(usage.projects[0].models[0].name, "Opus 5.5");
    assert!((usage.projects[0].models[0].share - 100.0).abs() < 1e-9);
    // 800 000 output tokens of Opus 5.5 at its list price, each response counted once.
    let expected = price::claude("claude-opus-5-5").unwrap().output * 0.8;
    let cost = usage.api_cost_usd.expect("Claude Code work has a price");
    assert!((cost - expected).abs() < 1e-9, "{cost} against {expected}");
}

#[test]
fn reads_only_what_was_appended_and_waits_for_a_whole_line() {
    let dir = TempDir::new("append");
    let file = dir.0.join("C--work-shop").join("s.jsonl");
    let source = Source::ClaudeCode(dir.0.clone());
    let mut index = Index::default();
    let first = response(
        "m1",
        "2026-11-28T10:00:00Z",
        r"C:\work\shop",
        "claude-opus-5-5",
        100,
    );
    let second = response(
        "m2",
        "2026-11-28T11:00:00Z",
        r"C:\work\shop",
        "claude-opus-5-5",
        100,
    );
    // The second line is still being written.
    append(&file, &format!("{first}\n{}", &second[..20]));
    scan(&mut index, &source, "2026-11-23T00:00:00Z");
    assert_eq!(index.entries.len(), 1);
    let offset = index.files[&file].offset;
    assert_eq!(offset, first.len() as u64 + 1);

    append(&file, &format!("{}\n", &second[20..]));
    scan(&mut index, &source, "2026-11-23T00:00:00Z");
    assert_eq!(index.entries.len(), 2);
    assert_eq!(
        index.files[&file].offset,
        fs::metadata(&file).unwrap().len()
    );
}

#[test]
fn a_line_too_long_to_hold_is_skipped() {
    let dir = TempDir::new("long-line");
    let file = dir.0.join("s.jsonl");
    let before = response(
        "m1",
        "2026-11-28T10:00:00Z",
        r"C:\w\s",
        "claude-opus-5-5",
        1,
    );
    let after = response(
        "m2",
        "2026-11-28T11:00:00Z",
        r"C:\w\s",
        "claude-opus-5-5",
        1,
    );
    let long = "x".repeat(5000);
    fs::write(&file, format!("{before}\n{long}\n{after}\n")).unwrap();
    let len = fs::metadata(&file).unwrap().len();
    let mut offset = 0;
    let mut seen = Vec::new();
    read_lines_from(&file, &mut offset, len, 2048, |line| seen.push(line.len())).unwrap();
    assert_eq!(seen, [before.len(), after.len()]);
    assert_eq!(offset, len);

    // A long line still being written waits, without moving on.
    fs::write(&file, format!("{before}\n{long}")).unwrap();
    let len = fs::metadata(&file).unwrap().len();
    let mut offset = 0;
    read_lines_from(&file, &mut offset, len, 2048, |_| {}).unwrap();
    assert_eq!(offset, before.len() as u64 + 1);
}

#[test]
fn a_rewritten_transcript_is_read_again() {
    let dir = TempDir::new("rewrite");
    let file = dir.0.join("C--work-shop").join("s.jsonl");
    let source = Source::ClaudeCode(dir.0.clone());
    let mut index = Index::default();
    let long = response(
        "m1",
        "2026-11-28T10:00:00Z",
        r"C:\work\shop",
        "claude-opus-5-5",
        100,
    );
    append(&file, &format!("{long}\n{long}\n"));
    scan(&mut index, &source, "2026-11-23T00:00:00Z");
    fs::write(
        &file,
        format!(
            "{}\n",
            response(
                "m9",
                "2026-11-28T10:00:00Z",
                r"C:\w\s",
                "claude-opus-5-5",
                1
            )
        ),
    )
    .unwrap();
    scan(&mut index, &source, "2026-11-23T00:00:00Z");
    assert!(index.entries.contains_key("m9"));
}

#[test]
fn worktrees_count_as_their_repository() {
    let dir = TempDir::new("worktrees");
    append(
        &dir.0.join("C--work-shop").join("a.jsonl"),
        &format!(
            "{}\n",
            response(
                "m1",
                "2026-11-28T10:00:00Z",
                r"C:\work\shop",
                "claude-opus-5-5",
                100
            )
        ),
    );
    append(
        &dir.0
            .join("C--work-shop--claude-worktrees-fix-2d4d6b")
            .join("b.jsonl"),
        &format!(
            "{}\n",
            response(
                "m2",
                "2026-11-28T11:00:00Z",
                r"C:\work\shop\.claude\worktrees\fix-2d4d6b",
                "claude-sonnet-5-5",
                100
            )
        ),
    );
    let usage = scan(
        &mut Index::default(),
        &Source::ClaudeCode(dir.0.clone()),
        "2026-11-23T00:00:00Z",
    );
    assert_eq!(shares(&usage), [("shop".into(), 100)]);
    let models: Vec<&str> = usage.projects[0]
        .models
        .iter()
        .map(|model| model.name.as_str())
        .collect();
    assert_eq!(models, ["Opus 5.5", "Sonnet 5.5"]);
}

#[test]
fn projects_of_the_same_name_are_told_apart() {
    let dir = TempDir::new("same-name");
    for (key, cwd, id) in [
        ("C--home-app", r"C:\home\app", "m1"),
        ("C--work-app", r"C:\work\app", "m2"),
    ] {
        append(
            &dir.0.join(key).join("s.jsonl"),
            &format!(
                "{}\n",
                response(id, "2026-11-28T10:00:00Z", cwd, "claude-opus-5-5", 100)
            ),
        );
    }
    let usage = scan(
        &mut Index::default(),
        &Source::ClaudeCode(dir.0.clone()),
        "2026-11-23T00:00:00Z",
    );
    let mut names: Vec<String> = usage.projects.iter().map(|p| p.name.clone()).collect();
    names.sort();
    assert_eq!(names, ["home/app", "work/app"]);
}

#[test]
fn the_same_folder_on_two_drives_gets_two_names() {
    let dir = TempDir::new("two-drives");
    for (key, cwd, id) in [
        ("C--work-shop", r"C:\work\shop", "m1"),
        ("D--work-shop", r"D:\work\shop", "m2"),
    ] {
        append(
            &dir.0.join(key).join("s.jsonl"),
            &format!(
                "{}\n",
                response(id, "2026-11-28T10:00:00Z", cwd, "claude-opus-5-5", 100)
            ),
        );
    }
    let usage = scan(
        &mut Index::default(),
        &Source::ClaudeCode(dir.0.clone()),
        "2026-11-23T00:00:00Z",
    );
    let mut names: Vec<String> = usage.projects.iter().map(|p| p.name.clone()).collect();
    names.sort();
    assert_eq!(names, ["work/shop", "work/shop (2)"]);
}

#[test]
fn projects_count_the_period_and_hours_the_last_two_weeks() {
    let dir = TempDir::new("periods");
    append(
        &dir.0.join("C--work-shop").join("s.jsonl"),
        &format!(
            "{}\n{}\n{}\n",
            response(
                "old",
                "2026-11-10T10:00:00Z",
                r"C:\work\shop",
                "claude-opus-5-5",
                100
            ),
            response(
                "last-week",
                "2026-11-20T10:40:00Z",
                r"C:\work\shop",
                "claude-opus-5-5",
                100
            ),
            response(
                "this-week",
                "2026-11-28T10:15:00Z",
                r"C:\work\shop",
                "claude-opus-5-5",
                300
            ),
        ),
    );
    let usage = scan(
        &mut Index::default(),
        &Source::ClaudeCode(dir.0.clone()),
        "2026-11-23T00:00:00Z",
    );
    assert_eq!(shares(&usage), [("shop".into(), 100)]);
    let hours: Vec<(i64, i64)> = usage
        .hours
        .iter()
        .map(|hour| {
            #[allow(clippy::cast_possible_truncation)]
            (hour.at, hour.share.round() as i64)
        })
        .collect();
    assert_eq!(
        hours,
        [
            (ms("2026-11-20T10:30:00Z"), 25),
            (ms("2026-11-28T10:15:00Z"), 75)
        ]
    );
    assert!(usage.hours_since.starts_with("2026-11-15T12:00:00"));
}

#[test]
fn asking_for_older_work_reads_the_files_again() {
    let dir = TempDir::new("horizon");
    append(
        &dir.0.join("C--work-shop").join("s.jsonl"),
        &format!(
            "{}\n",
            response(
                "old",
                "2026-10-20T10:00:00Z",
                r"C:\work\shop",
                "claude-opus-5-5",
                100
            )
        ),
    );
    let source = Source::ClaudeCode(dir.0.clone());
    let mut index = Index::default();
    let usage = scan(&mut index, &source, "2026-11-23T00:00:00Z");
    assert_eq!(usage.projects, []);
    assert!(index.is_stale(ms("2026-10-01T00:00:00Z")));
    let usage = scan(&mut index, &source, "2026-10-01T00:00:00Z");
    assert_eq!(shares(&usage), [("shop".into(), 100)]);
}

#[test]
fn codex_sessions_are_read_compressed_and_filed_under_their_repository() {
    let dir = TempDir::new("codex");
    let repo = dir.0.join("repo");
    fs::create_dir_all(repo.join(".git")).unwrap();
    fs::create_dir_all(repo.join("api")).unwrap();
    let sessions = dir.0.join("sessions");
    let day = sessions.join("2026").join("11").join("28");
    fs::create_dir_all(&day).unwrap();
    let cwd = repo.join("api").to_string_lossy().replace('\\', "\\\\");
    let live = format!(
        "{{\"timestamp\":\"2026-11-28T09:00:00Z\",\"type\":\"turn_context\",\"payload\":{{\"cwd\":\"{cwd}\",\"model\":\"gpt-5.5-codex\"}}}}\n{{\"timestamp\":\"2026-11-28T09:00:05Z\",\"type\":\"token_usage_record\",\"payload\":{{\"response_id\":\"resp_live\",\"usage\":{{\"input_tokens\":1000,\"output_tokens\":100}}}}}}\n"
    );
    fs::write(day.join("rollout-a.jsonl"), live).unwrap();
    fs::write(
        day.join("rollout-b.jsonl.zst"),
        include_bytes!("../../../fixtures/codex-session.sample.jsonl.zst"),
    )
    .unwrap();

    let usage = scan(
        &mut Index::default(),
        &Source::Codex(sessions.clone()),
        "2026-11-15T00:00:00Z",
    );
    let names: Vec<&str> = usage.projects.iter().map(|p| p.name.as_str()).collect();
    assert!(
        names.contains(&"repo"),
        "the subfolder belongs to the repository: {names:?}"
    );
    assert!(
        names.contains(&"shop"),
        "the sample session works in C:\\work\\shop: {names:?}"
    );
    assert_eq!(usage.source, SourceKind::Codex);
    assert_eq!(
        usage.api_cost_usd, None,
        "Codex weights are proportions, not prices"
    );
}

#[test]
fn a_missing_folder_reads_as_nothing() {
    let dir = TempDir::new("missing");
    let source = Source::ClaudeCode(dir.0.join("nope"));
    assert_eq!(read(&source, ms("2026-11-23T00:00:00Z"), ms(NOW)), None);
}

/// Reads the folder in `LIMVO_SESSIONS` (a Claude Code `projects` folder) and
/// prints the split, for checking against real transcripts by hand:
/// `LIMVO_SESSIONS=~/.claude/projects cargo test --release real_sessions -- --ignored --nocapture`
#[test]
#[ignore = "reads the transcripts of this computer"]
fn real_sessions() {
    let Ok(root) = std::env::var("LIMVO_SESSIONS") else {
        return;
    };
    let since = std::env::var("LIMVO_SINCE").map_or(ms(NOW) - 7 * DAY_MS, |at| ms(&at));
    let now = jiff::Timestamp::now().as_millisecond();
    let source = Source::ClaudeCode(PathBuf::from(root));
    let started = std::time::Instant::now();
    let usage = read(&source, since, now).unwrap();
    let cold = started.elapsed();
    let started = std::time::Instant::now();
    INDEXES
        .lock()
        .unwrap()
        .values_mut()
        .for_each(|index| index.scanned_at = None);
    read(&source, since, now).unwrap();
    println!("cold {cold:?}, warm {:?}", started.elapsed());
    for project in &usage.projects {
        println!(
            "{:>6.2}% {} {:?}",
            project.share, project.name, project.models
        );
    }
    println!("{} hours", usage.hours.len());
}

#[test]
fn network_paths_are_never_looked_at() {
    for path in [
        r"\\server\share\repo",
        "//server/share/repo",
        r"\\?\UNC\server\share\repo",
        r"\??\UNC\server\share\repo",
        "//?/UNC/server/share/repo",
    ] {
        assert!(is_network_path(path), "{path}");
        assert_eq!(project_root(path), path.to_owned());
    }
    for path in [
        r"C:\work\shop",
        r"\\?\C:\work\shop",
        r"\??\C:\work\shop",
        "/home/me/shop",
    ] {
        assert!(!is_network_path(path), "{path}");
    }
}
