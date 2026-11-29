//! Reads one Codex session file.
//!
//! Codex keeps a session as JSON lines under `sessions/<year>/<month>/<day>`,
//! compressed with zstd (`.jsonl.zst`) once the session is closed. Newer
//! versions log every response as a `token_usage_record` with its id; older
//! ones log a `token_count` event after each response whose
//! `last_token_usage` is that response's usage and whose running total says
//! whether it is new. The working folder and the model come from the
//! `session_meta` and `turn_context` lines that precede the responses.

use std::io::Read;

use memchr::memmem;
use serde::Deserialize;

use super::price::{self, Tokens};

/// One response of a session.
#[derive(Debug, Clone, PartialEq)]
pub struct Response {
    pub id: String,
    pub at_ms: i64,
    pub model: String,
    pub cost: f64,
    pub cwd: Option<String>,
}

/// A session file is decompressed in memory, and no further than this, so
/// a damaged or crafted file cannot take the memory of the computer.
const MAX_SESSION_BYTES: u64 = 256 * 1024 * 1024;

/// The text of a session file, decompressing `.zst` files.
pub fn decode(bytes: Vec<u8>, compressed: bool) -> Option<Vec<u8>> {
    if !compressed {
        return Some(bytes);
    }
    let decoder = ruzstd::decoding::StreamingDecoder::new(bytes.as_slice()).ok()?;
    let mut text = Vec::new();
    decoder
        .take(MAX_SESSION_BYTES)
        .read_to_end(&mut text)
        .ok()?;
    Some(text)
}

#[derive(Deserialize)]
struct Line {
    #[serde(rename = "type")]
    kind: Option<String>,
    timestamp: Option<String>,
    payload: Option<Payload>,
}

#[derive(Deserialize)]
struct Payload {
    #[serde(rename = "type")]
    kind: Option<String>,
    cwd: Option<String>,
    model: Option<String>,
    response_id: Option<String>,
    usage: Option<Usage>,
    info: Option<Info>,
    thread_settings: Option<ThreadSettings>,
}

#[derive(Deserialize)]
struct ThreadSettings {
    model: Option<String>,
}

#[derive(Deserialize)]
struct Info {
    total_token_usage: Option<Usage>,
    last_token_usage: Option<Usage>,
}

#[derive(Deserialize, Default, Clone, Copy)]
#[serde(default)]
#[allow(clippy::struct_field_names, reason = "the names Codex logs")]
struct Usage {
    /// Includes the cached part.
    input_tokens: u64,
    cached_input_tokens: u64,
    /// Includes the reasoning tokens.
    output_tokens: u64,
    total_tokens: u64,
}

impl Usage {
    fn cost(self) -> f64 {
        let tokens = Tokens {
            input: self.input_tokens.saturating_sub(self.cached_input_tokens),
            output: self.output_tokens,
            cache_read: self.cached_input_tokens,
            ..Tokens::default()
        };
        price::weigh(price::CODEX, tokens, 1.0)
    }
}

/// Every response in a session's text. `name` tells the sessions apart for
/// the older format, whose responses carry no id.
pub fn parse(text: &[u8], name: &str) -> Vec<Response> {
    let mut cwd: Option<String> = None;
    let mut model = String::from("codex");
    let mut records = Vec::new();
    let mut counts = Vec::new();
    let mut last_total = 0;

    for raw in text.split(|&byte| byte == b'\n') {
        if !is_interesting(raw) {
            continue;
        }
        let Ok(line) = serde_json::from_slice::<Line>(raw) else {
            continue;
        };
        let Some(payload) = line.payload else {
            continue;
        };
        let at_ms = line
            .timestamp
            .as_deref()
            .and_then(|stamp| stamp.parse::<jiff::Timestamp>().ok())
            .map(jiff::Timestamp::as_millisecond);
        let kind = line.kind.as_deref().unwrap_or_default();
        let inner = payload.kind.as_deref().unwrap_or_default();

        if let Some(next) = payload
            .cwd
            .filter(|_| matches!(kind, "session_meta" | "turn_context"))
        {
            cwd = Some(next);
        }
        if let Some(next) = payload
            .model
            .filter(|_| kind == "turn_context")
            .or(payload.thread_settings.and_then(|settings| settings.model))
        {
            model = next;
        }
        match (kind, inner) {
            ("token_usage_record", _) => {
                if let (Some(id), Some(usage), Some(at_ms)) =
                    (payload.response_id, payload.usage, at_ms)
                {
                    records.push(response(id, at_ms, &model, usage, cwd.as_ref()));
                }
            }
            ("event_msg", "token_count") => {
                let Some(info) = payload.info else { continue };
                let (Some(total), Some(last), Some(at_ms)) =
                    (info.total_token_usage, info.last_token_usage, at_ms)
                else {
                    continue;
                };
                // The same count is repeated when only the rate limits changed.
                if total.total_tokens <= last_total {
                    continue;
                }
                last_total = total.total_tokens;
                let id = format!("{name}#{}", total.total_tokens);
                counts.push(response(id, at_ms, &model, last, cwd.as_ref()));
            }
            _ => {}
        }
    }
    let mut responses = if records.is_empty() { counts } else { records };
    responses.retain(|response| response.cost > 0.0);
    responses
}

fn response(id: String, at_ms: i64, model: &str, usage: Usage, cwd: Option<&String>) -> Response {
    Response {
        id,
        at_ms,
        model: model.to_owned(),
        cost: usage.cost(),
        cwd: cwd.cloned(),
    }
}

/// Only these lines are worth parsing; the rest are prompts, tool calls and output.
fn is_interesting(line: &[u8]) -> bool {
    [
        b"\"token_usage_record\"".as_slice(),
        b"\"token_count\"",
        b"\"turn_context\"",
        b"\"session_meta\"",
        b"\"thread_settings_applied\"",
    ]
    .iter()
    .any(|needle| memmem::find(line, needle).is_some())
}

#[cfg(test)]
mod tests {
    use super::*;

    const NEW_FORMAT: &str = r#"{"timestamp":"2026-11-03T22:44:02.124Z","type":"session_meta","payload":{"id":"s1","cwd":"C:\\work\\shop"}}
{"timestamp":"2026-11-03T22:44:02.772Z","type":"turn_context","payload":{"cwd":"C:\\work\\shop","model":"gpt-5.5-codex"}}
{"timestamp":"2026-11-03T22:44:06.391Z","type":"token_usage_record","payload":{"response_id":"resp_1","usage":{"input_tokens":1000000,"cached_input_tokens":0,"output_tokens":0,"total_tokens":1000000}}}
{"timestamp":"2026-11-03T22:44:06.398Z","type":"event_msg","payload":{"type":"token_count","info":{"total_token_usage":{"input_tokens":1000000,"total_tokens":1000000},"last_token_usage":{"input_tokens":1000000,"total_tokens":1000000}}}}"#;

    const OLD_FORMAT: &str = r#"{"timestamp":"2026-05-28T15:29:49.163Z","type":"turn_context","payload":{"cwd":"C:\\work\\flowy","model":"gpt-5.3-codex"}}
{"timestamp":"2026-05-28T15:31:59.291Z","type":"event_msg","payload":{"type":"token_count","info":{"total_token_usage":{"input_tokens":1000000,"cached_input_tokens":1000000,"output_tokens":0,"total_tokens":1000000},"last_token_usage":{"input_tokens":1000000,"cached_input_tokens":1000000,"output_tokens":0,"total_tokens":1000000}}}}
{"timestamp":"2026-05-28T15:32:00.000Z","type":"event_msg","payload":{"type":"token_count","info":{"total_token_usage":{"input_tokens":1000000,"cached_input_tokens":1000000,"output_tokens":0,"total_tokens":1000000},"last_token_usage":{"input_tokens":1000000,"cached_input_tokens":1000000,"output_tokens":0,"total_tokens":1000000}}}}
{"timestamp":"2026-05-28T15:33:00.000Z","type":"event_msg","payload":{"type":"token_count","info":{"total_token_usage":{"input_tokens":1000000,"cached_input_tokens":1000000,"output_tokens":1000000,"total_tokens":2000000},"last_token_usage":{"input_tokens":0,"output_tokens":1000000,"total_tokens":1000000}}}}"#;

    #[test]
    fn reads_responses_by_id_and_ignores_the_running_counts() {
        let responses = parse(NEW_FORMAT.as_bytes(), "a");
        assert_eq!(responses.len(), 1);
        assert_eq!(responses[0].id, "resp_1");
        assert_eq!(responses[0].model, "gpt-5.5-codex");
        assert_eq!(responses[0].cwd.as_deref(), Some(r"C:\work\shop"));
        assert!((responses[0].cost - 1.25).abs() < 1e-9);
    }

    #[test]
    fn reads_the_older_format_once_per_response() {
        let responses = parse(OLD_FORMAT.as_bytes(), "b");
        assert_eq!(responses.len(), 2, "the repeated count is skipped");
        assert!(
            (responses[0].cost - 0.125).abs() < 1e-9,
            "cached input is cheap"
        );
        assert!((responses[1].cost - 10.0).abs() < 1e-9);
        assert_eq!(responses[1].cwd.as_deref(), Some(r"C:\work\flowy"));
    }

    #[test]
    fn decompresses_closed_sessions() {
        let compressed = include_bytes!("../../../fixtures/codex-session.sample.jsonl.zst");
        let text = decode(compressed.to_vec(), true).unwrap();
        let responses = parse(&text, "c");
        assert_eq!(responses.len(), 2);
        assert!(responses.iter().all(|response| response.cwd.is_some()));
    }

    #[test]
    fn rejects_damaged_files() {
        assert_eq!(decode(b"not zstd".to_vec(), true), None);
    }
}
