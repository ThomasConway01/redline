//! Demo mode (`redline --demo`): realistic fake data for screenshots,
//! development, and trying Redline without any accounts.

use std::collections::BTreeMap;
use std::sync::Arc;

use chrono::{Duration, Utc};

use crate::history::{DayAgg, Report};
use crate::model::{Account, Limit, PROVIDERS, ProviderId, Snapshot, Status, Tokens};
use crate::pricing::{ClaudeUsage, claude_cost};

fn limit(id: &str, label: &str, group: Option<&str>, used: f32, reset_mins: i64, window_mins: i64) -> Limit {
    Limit {
        id: id.into(),
        label: label.into(),
        group: group.map(str::to_string),
        used_pct: used,
        resets_at: Some(Utc::now() + Duration::minutes(reset_mins)),
        window: Some(Duration::minutes(window_mins)),
    }
}

pub fn snapshots() -> [Snapshot; PROVIDERS] {
    let mut claude = Snapshot::new(ProviderId::Claude, Status::Ok);
    claude.account =
        Account { email: Some("ada@lovelace.dev".into()), plan: Some("Max 20x".into()), organization: Some("Analytical Engines".into()) };
    claude.limits = vec![
        limit("claude.session", "Session", None, 68.0, 102, 300),
        limit("claude.weekly", "Weekly · all models", None, 41.0, 4 * 1440 + 260, 10_080),
        limit("claude.weekly.opus", "Weekly · Opus", None, 57.0, 4 * 1440 + 260, 10_080),
    ];
    claude.breakdown = vec![("Claude Code".into(), 84.0), ("Chats".into(), 12.0), ("Cowork".into(), 4.0)];
    claude.notes = vec![("Extra usage".into(), "Off".into())];
    claude.source = "Claude OAuth usage API".into();

    let mut codex = Snapshot::new(ProviderId::Codex, Status::Ok);
    codex.account = Account { email: Some("ada@lovelace.dev".into()), plan: Some("Pro".into()), organization: None };
    codex.limits = vec![
        limit("codex.codex.primary", "Session", None, 34.0, 131, 300),
        limit("codex.codex.secondary", "Weekly", None, 22.0, 2 * 1440 + 600, 10_080),
    ];
    codex.notes = vec![("Credits".into(), "Unlimited".into())];
    codex.source = "codex app-server".into();

    let mut ag = Snapshot::new(ProviderId::Antigravity, Status::Ok);
    ag.account = Account { email: None, plan: Some("Ultra".into()), organization: None };
    ag.limits = vec![
        limit("antigravity.gemini-5h", "Session", Some("Gemini"), 91.0, 37, 300),
        limit("antigravity.gemini-weekly", "Weekly", Some("Gemini"), 47.0, 1440 + 300, 10_080),
        limit("antigravity.3p-5h", "Session", Some("Claude & GPT"), 12.0, 220, 300),
        limit("antigravity.3p-weekly", "Weekly", Some("Claude & GPT"), 5.0, 1440 + 300, 10_080),
    ];
    ag.notes = vec![
        ("Gemini".into(), "Gemini Neon, Gemini Carbon, Gemini Helium".into()),
        ("Claude & GPT".into(), "Claude Opus 5.5, Claude Sonnet 5.5".into()),
    ];
    ag.source = "agy usage --json".into();

    [claude, codex, ag]
}

/// Deterministic xorshift so demo screenshots are stable.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % 10_000) as f64 / 10_000.0
    }
}

pub fn history() -> Report {
    let mut rng = Rng(0x5EED_CAFE_F00D);
    let today = Report::today();
    let mut days = BTreeMap::new();
    let claude_models: [(&str, f64); 3] = [("claude-opus-5-5", 0.62), ("claude-sonnet-5-5", 0.30), ("claude-haiku-5-5", 0.08)];
    let codex_models: [(&str, f64); 2] = [("gpt-5.6-terra", 0.8), ("gpt-5.6-mini", 0.2)];

    for back in 0..300i64 {
        let date = today - Duration::days(back);
        let weekday = chrono::Datelike::weekday(&date).num_days_from_monday();
        let weekend = weekday >= 5;
        let skip = rng.next() < if weekend { 0.45 } else { 0.07 };
        if skip && back > 1 {
            continue;
        }
        let trend = 1.0 + (300 - back) as f64 / 160.0;
        let mood = 0.35 + rng.next() * 1.3;
        let base = if weekend { 0.35 } else { 1.0 } * trend * mood;
        let mut agg = DayAgg::default();

        let claude_total = 9_000_000.0 * base;
        for (m, share) in claude_models {
            let n = claude_total * share;
            let u = ClaudeUsage {
                input: (n * 0.004) as u64,
                output: (n * 0.012) as u64,
                cache_read: (n * 0.90) as u64,
                cache_write_1h: (n * 0.084) as u64,
                ..Default::default()
            };
            let tokens = Tokens { input: u.input, output: u.output, cache_read: u.cache_read, cache_write: u.cache_write_1h };
            let cost = claude_cost(m, &u).unwrap_or(0.0);
            let requests = (n / 60_000.0) as u32 + 1;
            add(&mut agg, ProviderId::Claude, m, tokens, cost, requests);
        }
        if back < 140 && rng.next() > 0.2 {
            let codex_total = 3_500_000.0 * base * (0.5 + rng.next());
            for (m, share) in codex_models {
                let n = codex_total * share;
                let tokens = Tokens { input: (n * 0.08) as u64, output: (n * 0.02) as u64, cache_read: (n * 0.9) as u64, cache_write: 0 };
                add(&mut agg, ProviderId::Codex, m, tokens, 0.0, (n / 45_000.0) as u32 + 1);
            }
        }
        days.insert(date, agg);
    }
    Report { days, files: 214, scan_ms: 640, generated_at: Some(Utc::now()), has_source: [true, true, false] }
}

fn add(agg: &mut DayAgg, p: ProviderId, model: &str, tokens: Tokens, cost: f64, requests: u32) {
    let i = p.index();
    agg.tokens[i].add(&tokens);
    agg.cost[i] += cost;
    agg.requests[i] += requests;
    let e = agg.models.entry((p, Arc::from(model))).or_default();
    e.tokens.add(&tokens);
    e.cost += cost;
    e.requests += requests;
}
