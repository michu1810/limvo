//! Reads one Claude Code transcript line.
//!
//! Claude Code writes an `assistant` line for every content block of a
//! response, each repeating the response's usage, so one response can appear
//! on several lines with the same message id. While a response streams, an
//! early line can carry a smaller count than the last, so the caller keeps
//! the largest one per id.

use memchr::memmem;
use serde::Deserialize;

use super::price::{self, Tokens};

/// What one line contributes, before it is filed under a project.
#[derive(Debug, Clone, PartialEq)]
pub struct Response {
    /// The message id, or the request id for lines without one.
    pub id: String,
    pub at_ms: i64,
    pub model: String,
    pub cost: f64,
    pub cwd: Option<String>,
}

#[derive(Deserialize)]
struct Line {
    #[serde(rename = "type")]
    kind: Option<String>,
    timestamp: Option<String>,
    cwd: Option<String>,
    #[serde(rename = "requestId")]
    request_id: Option<String>,
    message: Option<Message>,
}

#[derive(Deserialize)]
struct Message {
    id: Option<String>,
    model: Option<String>,
    usage: Option<Usage>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Usage {
    input_tokens: u64,
    output_tokens: u64,
    cache_creation_input_tokens: u64,
    cache_read_input_tokens: u64,
    cache_creation: Option<CacheCreation>,
    speed: Option<String>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct CacheCreation {
    ephemeral_5m_input_tokens: u64,
    ephemeral_1h_input_tokens: u64,
}

/// The response a line reports, or `None` for every other kind of line.
/// The cheap byte search keeps the parser away from the many lines that
/// carry no usage: prompts, tool results and file snapshots.
pub fn parse(line: &[u8]) -> Option<Response> {
    if memmem::find(line, b"\"usage\":").is_none() || memmem::find(line, b"\"assistant\"").is_none()
    {
        return None;
    }
    let line: Line = serde_json::from_slice(line).ok()?;
    if line.kind.as_deref() != Some("assistant") {
        return None;
    }
    let message = line.message?;
    let usage = message.usage?;
    let model = message.model?;
    let price = price::claude(&model)?;
    let id = message.id.or(line.request_id)?;
    let at_ms = line
        .timestamp?
        .parse::<jiff::Timestamp>()
        .ok()?
        .as_millisecond();

    // The split by lifetime is newer than the total; without it, a cache write
    // is counted at the five-minute price, the cheaper of the two.
    let (five_minutes, one_hour) = match usage.cache_creation {
        Some(split)
            if split.ephemeral_5m_input_tokens + split.ephemeral_1h_input_tokens
                == usage.cache_creation_input_tokens =>
        {
            (
                split.ephemeral_5m_input_tokens,
                split.ephemeral_1h_input_tokens,
            )
        }
        _ => (usage.cache_creation_input_tokens, 0),
    };
    let tokens = Tokens {
        input: usage.input_tokens,
        output: usage.output_tokens,
        cache_read: usage.cache_read_input_tokens,
        cache_write_5m: five_minutes,
        cache_write_1h: one_hour,
    };
    let multiplier = if usage.speed.as_deref() == Some("fast") {
        2.0
    } else {
        1.0
    };
    let cost = price::weigh(price, tokens, multiplier);
    (cost > 0.0).then_some(Response {
        id,
        at_ms,
        model,
        cost,
        cwd: line.cwd,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(extra: &str) -> String {
        format!(
            r#"{{"type":"assistant","timestamp":"2026-11-28T10:00:00.000Z","cwd":"C:\\work\\shop","requestId":"req_1","message":{{"model":"claude-opus-5-5","id":"msg_1","type":"message","role":"assistant","content":[{{"type":"text","text":"\"usage\": not this one"}}],"usage":{{"input_tokens":1000000,"output_tokens":0,"cache_creation_input_tokens":0,"cache_read_input_tokens":0{extra}}}}}}}"#
        )
    }

    #[test]
    fn reads_a_response() {
        let response = parse(line("").as_bytes()).unwrap();
        assert_eq!(response.id, "msg_1");
        assert_eq!(response.model, "claude-opus-5-5");
        assert_eq!(response.cwd.as_deref(), Some(r"C:\work\shop"));
        assert!((response.cost - 4.0).abs() < 1e-9);
        assert_eq!(
            response.at_ms,
            "2026-11-28T10:00:00Z"
                .parse::<jiff::Timestamp>()
                .unwrap()
                .as_millisecond()
        );
    }

    #[test]
    fn fast_mode_counts_twice() {
        let response = parse(line(r#","speed":"fast""#).as_bytes()).unwrap();
        assert!((response.cost - 8.0).abs() < 1e-9);
    }

    #[test]
    fn splits_cache_writes_by_lifetime() {
        let text = r#"{"type":"assistant","timestamp":"2026-11-28T10:00:00Z","message":{"model":"claude-opus-5-5","id":"m","usage":{"input_tokens":0,"output_tokens":0,"cache_read_input_tokens":0,"cache_creation_input_tokens":1000000,"cache_creation":{"ephemeral_5m_input_tokens":0,"ephemeral_1h_input_tokens":1000000}}}}"#;
        assert!((parse(text.as_bytes()).unwrap().cost - 8.0).abs() < 1e-9);
    }

    #[test]
    fn skips_lines_without_a_response() {
        let user = r#"{"type":"user","timestamp":"2026-11-28T10:00:00Z","message":{"role":"user","content":"what is \"usage\":"}}"#;
        assert_eq!(parse(user.as_bytes()), None);
        assert_eq!(parse(b"not json \"usage\": \"assistant\""), None);
        let synthetic = line("").replace("claude-opus-5-5", "<synthetic>");
        assert_eq!(parse(synthetic.as_bytes()), None);
    }

    #[test]
    fn falls_back_to_the_request_id() {
        let text = line("").replace(r#""id":"msg_1","#, "");
        assert_eq!(parse(text.as_bytes()).unwrap().id, "req_1");
    }
}
