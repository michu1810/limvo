//! Weights that turn token counts into comparable amounts of work.
//!
//! A plan limit is not a token count: an output token costs several times an
//! input token, a cache read a small fraction of one, and a larger model more
//! than a smaller one. Weighting every response by the list price of its model
//! makes a project that ran Fable for an hour weigh more than one that ran
//! Haiku all day, as it does against the limit. For shares only the
//! proportions matter. The Claude prices are the real list prices, so their
//! sum is also shown, when the user asks, as what the work would have cost
//! through the API; the Codex weights are proportions only and never shown.

/// List prices in dollars per million tokens.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Price {
    pub input: f64,
    pub output: f64,
    /// A cache read, which several models price below a tenth of the input.
    pub cache_read: f64,
}

impl Price {
    const fn new(input: f64, output: f64, cache_read: f64) -> Self {
        Self {
            input,
            output,
            cache_read,
        }
    }
}

/// Claude models by the start of their id, the most specific first. A model
/// that is not listed falls back to its family below, so a new release is
/// weighted sensibly before this table learns its price.
const CLAUDE: &[(&str, Price)] = &[
    ("fable-5-2", Price::new(8.0, 40.0, 0.2)),
    ("mythos-5-2", Price::new(8.0, 40.0, 0.2)),
    ("fable-5", Price::new(10.0, 50.0, 1.0)),
    ("mythos-5", Price::new(10.0, 50.0, 1.0)),
    ("opus-5-5", Price::new(4.0, 20.0, 0.2)),
    ("opus-5", Price::new(5.0, 25.0, 0.5)),
    ("opus-4-8", Price::new(5.0, 25.0, 0.5)),
    ("opus-4-7", Price::new(5.0, 25.0, 0.5)),
    ("opus-4-6", Price::new(5.0, 25.0, 0.5)),
    ("opus-4-5", Price::new(5.0, 25.0, 0.5)),
    ("opus-4", Price::new(15.0, 75.0, 1.5)),
    ("sonnet-5-5", Price::new(2.0, 10.0, 0.1)),
    ("sonnet-5", Price::new(2.0, 10.0, 0.2)),
    ("sonnet-4", Price::new(3.0, 15.0, 0.3)),
    ("haiku-5-5", Price::new(0.1, 0.5, 0.01)),
    ("haiku-4-5", Price::new(1.0, 5.0, 0.1)),
    ("haiku-3-5", Price::new(0.8, 4.0, 0.08)),
];

/// Families, for models the table above does not know yet.
const CLAUDE_FAMILIES: &[(&str, Price)] = &[
    ("fable", Price::new(8.0, 40.0, 0.2)),
    ("mythos", Price::new(8.0, 40.0, 0.2)),
    ("opus", Price::new(5.0, 25.0, 0.5)),
    ("sonnet", Price::new(3.0, 15.0, 0.3)),
    ("haiku", Price::new(1.0, 5.0, 0.1)),
];

const CLAUDE_UNKNOWN: Price = Price::new(3.0, 15.0, 0.3);

/// Codex runs on one family of models whose limits weigh output and cached
/// input the way their prices do; the absolute level is irrelevant for shares.
pub const CODEX: Price = Price::new(1.25, 10.0, 0.125);

/// The price of a Claude model, or `None` for responses that cost nothing,
/// such as the `<synthetic>` messages Claude Code writes for errors.
pub fn claude(model: &str) -> Option<Price> {
    let id = model.strip_prefix("claude-").unwrap_or(model);
    if id.starts_with('<') || id.is_empty() {
        return None;
    }
    if let Some((_, price)) = CLAUDE.iter().find(|(prefix, _)| matches_id(id, prefix)) {
        return Some(*price);
    }
    Some(
        CLAUDE_FAMILIES
            .iter()
            .find(|(family, _)| id.contains(family))
            .map_or(CLAUDE_UNKNOWN, |(_, price)| *price),
    )
}

/// Whole parts only: `opus-4` matches `opus-4-1` but not `opus-45`. The table
/// lists `opus-5-5` before `opus-5`, so the more specific entry wins.
fn matches_id(id: &str, prefix: &str) -> bool {
    id.strip_prefix(prefix)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('-'))
}

/// Token counts of one response, as the tools log them.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Tokens {
    /// Input read at the full price.
    pub input: u64,
    pub output: u64,
    pub cache_read: u64,
    /// Input written to a cache that lives five minutes (1.25 times the input price).
    pub cache_write_5m: u64,
    /// Input written to a cache that lives an hour (twice the input price).
    pub cache_write_1h: u64,
}

/// The weight of one response in dollars of list price. `multiplier` covers
/// fast mode, which costs twice as much.
pub fn weigh(price: Price, tokens: Tokens, multiplier: f64) -> f64 {
    #[allow(clippy::cast_precision_loss)]
    let count = |n: u64| n as f64;
    let dollars = count(tokens.input) * price.input
        + count(tokens.output) * price.output
        + count(tokens.cache_read) * price.cache_read
        + count(tokens.cache_write_5m) * price.input * 1.25
        + count(tokens.cache_write_1h) * price.input * 2.0;
    dollars / 1_000_000.0 * multiplier
}

/// A short name for a model, as the interface shows it: `claude-opus-5-5`
/// becomes `Opus 5.5`, `claude-haiku-4-5-20251001` becomes `Haiku 4.5`.
/// Names that do not follow the Claude pattern are returned as they are.
pub fn display_name(model: &str) -> String {
    let Some(id) = model.strip_prefix("claude-") else {
        return model.to_owned();
    };
    let mut parts = id.split('-').peekable();
    let Some(family) = parts.next() else {
        return model.to_owned();
    };
    let version: Vec<&str> = parts
        .take_while(|part| part.len() < 8 && part.bytes().all(|b| b.is_ascii_digit()))
        .collect();
    let mut name = String::new();
    let mut chars = family.chars();
    if let Some(first) = chars.next() {
        name.extend(first.to_uppercase());
        name.push_str(chars.as_str());
    }
    if !version.is_empty() {
        name.push(' ');
        name.push_str(&version.join("."));
    }
    name
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_exact_model_before_its_family() {
        assert_eq!(claude("claude-opus-5-5").unwrap().input, 4.0);
        assert_eq!(claude("claude-opus-5").unwrap().input, 5.0);
        assert_eq!(claude("claude-opus-4-1").unwrap().input, 15.0);
        assert_eq!(claude("claude-fable-5-2").unwrap().output, 40.0);
        assert_eq!(claude("claude-haiku-4-5-20251001").unwrap().input, 1.0);
    }

    #[test]
    fn weighs_an_unknown_model_by_its_family() {
        assert_eq!(claude("claude-opus-6").unwrap().input, 5.0);
        assert_eq!(claude("claude-sonnet-7-1").unwrap().input, 3.0);
        assert_eq!(claude("claude-something").unwrap(), CLAUDE_UNKNOWN);
    }

    #[test]
    fn synthetic_messages_cost_nothing() {
        assert_eq!(claude("<synthetic>"), None);
    }

    #[test]
    fn output_and_cache_writes_weigh_more_than_reads() {
        let price = claude("claude-opus-5-5").unwrap();
        let one = |tokens: Tokens| weigh(price, tokens, 1.0);
        let million = 1_000_000;
        assert!(
            (one(Tokens {
                output: million,
                ..Tokens::default()
            }) - 20.0)
                .abs()
                < 1e-9
        );
        assert!(
            (one(Tokens {
                cache_read: million,
                ..Tokens::default()
            }) - 0.2)
                .abs()
                < 1e-9
        );
        assert!(
            (one(Tokens {
                cache_write_5m: million,
                ..Tokens::default()
            }) - 5.0)
                .abs()
                < 1e-9
        );
        assert!(
            (one(Tokens {
                cache_write_1h: million,
                ..Tokens::default()
            }) - 8.0)
                .abs()
                < 1e-9
        );
        assert!(
            (weigh(
                price,
                Tokens {
                    input: million,
                    ..Tokens::default()
                },
                2.0
            ) - 8.0)
                .abs()
                < 1e-9
        );
    }

    #[test]
    fn names_models_the_way_people_say_them() {
        assert_eq!(display_name("claude-opus-5-5"), "Opus 5.5");
        assert_eq!(display_name("claude-fable-5-2"), "Fable 5.2");
        assert_eq!(display_name("claude-opus-5"), "Opus 5");
        assert_eq!(display_name("claude-haiku-4-5-20251001"), "Haiku 4.5");
        assert_eq!(display_name("gpt-5.3-codex"), "gpt-5.3-codex");
    }
}
