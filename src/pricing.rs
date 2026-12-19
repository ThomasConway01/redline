//! API-equivalent pricing for Claude models.
//!
//! Subscription plans are not billed per token. Redline shows what the same
//! tokens *would* have cost on the Claude API, a handy "value" metric.
//! Prices are USD per million tokens, from
//! <https://platform.claude.com/docs/en/about-claude/pricing>.
//! PRs that update this table are very welcome.

/// Per-model base prices (USD / MTok).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Price {
    pub input: f64,
    pub output: f64,
    /// Cache-hit price as a multiple of `input` (0.025 – 0.1).
    pub cache_read_mult: f64,
    /// Fast-mode (input, output) prices where the model supports it.
    pub fast: Option<(f64, f64)>,
    /// Haiku 5.5 bills prompts > 100k tokens at higher (input, output) prices.
    pub long_prompt: Option<(f64, f64)>,
}

const fn p(input: f64, output: f64, cache_read_mult: f64) -> Price {
    Price { input, output, cache_read_mult, fast: None, long_prompt: None }
}

/// Look up a model id such as `claude-opus-5-5`, `claude-sonnet-4-5-20250929`
/// or `claude-3-7-sonnet-20250219`.
pub fn claude_price(model: &str) -> Option<Price> {
    let m = model.to_ascii_lowercase().replace('.', "-");
    let mut family = None;
    let mut nums: Vec<u32> = Vec::new();
    for part in m.split(['-', '_', '@', ':']) {
        match part {
            "opus" | "sonnet" | "haiku" | "fable" | "mythos" => family = Some(part.to_string()),
            // Version numbers are short; 8-digit snapshot dates are ignored.
            n if !n.is_empty() && n.len() <= 2 && n.chars().all(|c| c.is_ascii_digit()) && nums.len() < 2 => {
                nums.push(n.parse().ok()?);
            }
            _ => {}
        }
    }
    let family = family?;
    let major = *nums.first()?;
    let minor = nums.get(1).copied().unwrap_or(0);

    Some(match (family.as_str(), major, minor) {
        ("fable" | "mythos", 5, 2) => Price { fast: Some((16.0, 80.0)), ..p(8.0, 40.0, 0.025) },
        ("fable" | "mythos", 5, 1) => p(10.0, 50.0, 0.025),
        ("fable" | "mythos", 5, _) => p(10.0, 50.0, 0.1),
        ("opus", 5, 5) => Price { fast: Some((8.0, 40.0)), ..p(4.0, 20.0, 0.05) },
        ("opus", 5, _) => Price { fast: Some((10.0, 50.0)), ..p(5.0, 25.0, 0.1) },
        ("opus", 4, 5..=9) => p(5.0, 25.0, 0.1),
        ("opus", 4, _) | ("opus", 3, _) => p(15.0, 75.0, 0.1),
        ("sonnet", 5, 5) => p(2.0, 10.0, 0.05),
        ("sonnet", 5, _) => p(2.0, 10.0, 0.1),
        ("sonnet", 3 | 4, _) => p(3.0, 15.0, 0.1),
        ("haiku", 5, _) => Price { long_prompt: Some((0.5, 2.5)), ..p(0.10, 0.50, 0.1) },
        ("haiku", 4, _) => p(1.0, 5.0, 0.1),
        ("haiku", 3, 5) => p(0.8, 4.0, 0.1),
        ("haiku", 3, _) => p(0.25, 1.25, 0.1),
        _ => return None,
    })
}

/// Token counts of a single request, as Claude Code logs them.
#[derive(Clone, Copy, Debug, Default)]
pub struct ClaudeUsage {
    pub input: u64,
    pub output: u64,
    pub cache_read: u64,
    pub cache_write_5m: u64,
    pub cache_write_1h: u64,
    pub fast: bool,
    pub us_only: bool,
}

/// API-equivalent cost of one request in USD.
pub fn claude_cost(model: &str, u: &ClaudeUsage) -> Option<f64> {
    let price = claude_price(model)?;
    let prompt = u.input + u.cache_read + u.cache_write_5m + u.cache_write_1h;
    let (mut input, mut output) = (price.input, price.output);
    if let (Some((li, lo)), true) = (price.long_prompt, prompt > 100_000) {
        input = li;
        output = lo;
    }
    if let (Some((fi, fo)), true) = (price.fast, u.fast) {
        input = fi;
        output = fo;
    }
    let cost = u.input as f64 * input
        + u.output as f64 * output
        + u.cache_read as f64 * input * price.cache_read_mult
        + u.cache_write_5m as f64 * input * 1.25
        + u.cache_write_1h as f64 * input * 2.0;
    let geo = if u.us_only { 1.1 } else { 1.0 };
    Some(cost * geo / 1_000_000.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_model_ids() {
        assert_eq!(claude_price("claude-opus-5-5").unwrap().input, 4.0);
        assert_eq!(claude_price("claude-opus-4-1-20250805").unwrap().input, 15.0);
        assert_eq!(claude_price("claude-opus-4-20250514").unwrap().input, 15.0);
        assert_eq!(claude_price("claude-opus-4-5-20251101").unwrap().input, 5.0);
        assert_eq!(claude_price("claude-sonnet-4-5-20250929").unwrap().input, 3.0);
        assert_eq!(claude_price("claude-3-7-sonnet-20250219").unwrap().input, 3.0);
        assert_eq!(claude_price("claude-sonnet-5-5").unwrap().output, 10.0);
        assert_eq!(claude_price("claude-haiku-4-5-20251001").unwrap().input, 1.0);
        assert_eq!(claude_price("claude-fable-5-2").unwrap().input, 8.0);
        assert!(claude_price("<synthetic>").is_none());
        assert!(claude_price("gpt-5").is_none());
    }

    #[test]
    fn cost_matches_docs_example() {
        // Docs: Opus 5.5, 10k uncached input, 40k cache reads, 15k output.
        let u = ClaudeUsage { input: 10_000, cache_read: 40_000, output: 15_000, ..Default::default() };
        let c = claude_cost("claude-opus-5-5", &u).unwrap();
        assert!((c - 0.348).abs() < 1e-9, "{c}");
    }

    #[test]
    fn cache_write_multipliers() {
        let u = ClaudeUsage { cache_write_5m: 1_000_000, ..Default::default() };
        assert!((claude_cost("claude-opus-5-5", &u).unwrap() - 5.0).abs() < 1e-9);
        let u = ClaudeUsage { cache_write_1h: 1_000_000, ..Default::default() };
        assert!((claude_cost("claude-opus-5-5", &u).unwrap() - 8.0).abs() < 1e-9);
    }
}
