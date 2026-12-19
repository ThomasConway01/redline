//! Local usage history, built from the logs the CLIs already write to disk.
//!
//! Nothing here touches the network. Files are parsed in parallel and cached
//! by (size, mtime), so rescans only re-read files that changed.

mod claude_logs;
mod codex_logs;

use std::collections::{BTreeMap, HashMap, HashSet};
use std::hash::{Hash, Hasher};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Instant, SystemTime};

use chrono::{DateTime, Local, NaiveDate, Utc};
use rayon::prelude::*;

use crate::model::{PROVIDERS, ProviderId, Tokens};

/// One model request.
#[derive(Clone, Debug)]
pub struct Entry {
    /// Dedupe key (0 = never dedupe).
    pub key: u64,
    /// Unix seconds.
    pub ts: i64,
    pub model: Arc<str>,
    pub tokens: Tokens,
    /// API-equivalent USD, when the model's price is known.
    pub cost: Option<f64>,
}

pub(crate) fn hash_key(provider: ProviderId, parts: &[&str]) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    provider.hash(&mut h);
    for p in parts {
        p.hash(&mut h);
    }
    h.finish().max(1)
}

#[derive(Clone, Debug, Default)]
pub struct ModelAgg {
    pub tokens: Tokens,
    pub cost: f64,
    pub requests: u32,
}

#[derive(Clone, Debug, Default)]
pub struct DayAgg {
    pub tokens: [Tokens; PROVIDERS],
    pub cost: [f64; PROVIDERS],
    pub requests: [u32; PROVIDERS],
    pub models: HashMap<(ProviderId, Arc<str>), ModelAgg>,
}

impl DayAgg {
    pub fn total_tokens(&self) -> u64 {
        self.tokens.iter().map(Tokens::total).sum()
    }
}

/// Aggregated history handed to the UI.
#[derive(Clone, Debug, Default)]
pub struct Report {
    pub days: BTreeMap<NaiveDate, DayAgg>,
    pub files: usize,
    pub scan_ms: u128,
    pub generated_at: Option<DateTime<Utc>>,
    /// Sources found on this machine, per provider.
    pub has_source: [bool; PROVIDERS],
}

/// Summary over a date range.
#[derive(Clone, Debug, Default)]
pub struct RangeSummary {
    pub tokens: [Tokens; PROVIDERS],
    pub cost: [f64; PROVIDERS],
    pub requests: [u32; PROVIDERS],
    pub models: Vec<(ProviderId, String, ModelAgg)>,
    pub active_days: u32,
}

impl RangeSummary {
    pub fn total_tokens(&self) -> u64 {
        self.tokens.iter().map(Tokens::total).sum()
    }
    pub fn total_cost(&self) -> f64 {
        self.cost.iter().sum()
    }
    pub fn total_requests(&self) -> u32 {
        self.requests.iter().sum()
    }
}

impl Report {
    pub fn today() -> NaiveDate {
        Local::now().date_naive()
    }

    /// Summarise the last `days` days (inclusive of today). `None` = all time.
    pub fn summary(&self, days: Option<u32>, filter: Option<ProviderId>) -> RangeSummary {
        let from = days.map(|d| Self::today() - chrono::Duration::days(d as i64 - 1));
        let mut s = RangeSummary::default();
        let mut models: HashMap<(ProviderId, Arc<str>), ModelAgg> = HashMap::new();
        for (date, d) in &self.days {
            if from.is_some_and(|f| *date < f) {
                continue;
            }
            let mut active = false;
            for p in ProviderId::ALL {
                if filter.is_some_and(|f| f != p) {
                    continue;
                }
                let i = p.index();
                s.tokens[i].add(&d.tokens[i]);
                s.cost[i] += d.cost[i];
                s.requests[i] += d.requests[i];
                active |= d.requests[i] > 0;
            }
            if active {
                s.active_days += 1;
            }
            for ((p, m), agg) in &d.models {
                if filter.is_some_and(|f| f != *p) {
                    continue;
                }
                let e = models.entry((*p, m.clone())).or_default();
                e.tokens.add(&agg.tokens);
                e.cost += agg.cost;
                e.requests += agg.requests;
            }
        }
        s.models = models.into_iter().map(|((p, m), a)| (p, m.to_string(), a)).collect();
        s.models.sort_by_key(|m| std::cmp::Reverse(m.2.tokens.total()));
        s
    }

    /// Daily totals for the last `n` days, oldest first.
    pub fn series(&self, n: u32, filter: Option<ProviderId>) -> Vec<(NaiveDate, [u64; PROVIDERS], f64)> {
        let today = Self::today();
        (0..n)
            .rev()
            .map(|i| {
                let date = today - chrono::Duration::days(i as i64);
                let mut v = [0u64; PROVIDERS];
                let mut cost = 0.0;
                if let Some(d) = self.days.get(&date) {
                    for p in ProviderId::ALL {
                        if filter.is_none_or(|f| f == p) {
                            v[p.index()] = d.tokens[p.index()].total();
                            cost += d.cost[p.index()];
                        }
                    }
                }
                (date, v, cost)
            })
            .collect()
    }

    /// Current streak of consecutive active days (ending today or yesterday).
    pub fn streak(&self) -> u32 {
        let mut day = Self::today();
        if !self.days.get(&day).is_some_and(|d| d.total_tokens() > 0) {
            day -= chrono::Duration::days(1);
        }
        let mut n = 0;
        while self.days.get(&day).is_some_and(|d| d.total_tokens() > 0) {
            n += 1;
            day -= chrono::Duration::days(1);
        }
        n
    }
}

struct Cached {
    len: u64,
    mtime: Option<SystemTime>,
    provider: ProviderId,
    entries: Arc<Vec<Entry>>,
}

/// Owns the per-file cache; lives on a background thread.
#[derive(Default)]
pub struct Scanner {
    cache: HashMap<PathBuf, Cached>,
}

impl Scanner {
    pub fn scan(&mut self) -> Report {
        let started = Instant::now();
        let mut found: Vec<(ProviderId, PathBuf, u64, Option<SystemTime>)> = Vec::new();
        let mut has_source = [false; PROVIDERS];

        for (path, meta) in claude_logs::files() {
            has_source[ProviderId::Claude.index()] = true;
            found.push((ProviderId::Claude, path, meta.len(), meta.modified().ok()));
        }
        for (path, meta) in crate::providers::codex::session_files() {
            has_source[ProviderId::Codex.index()] = true;
            found.push((ProviderId::Codex, path, meta.len(), meta.modified().ok()));
        }

        let todo: Vec<_> =
            found.iter().filter(|(_, p, len, mtime)| !self.cache.get(p).is_some_and(|c| c.len == *len && c.mtime == *mtime)).collect();

        let parsed: Vec<(PathBuf, Cached)> = todo
            .par_iter()
            .map(|(provider, path, len, mtime)| {
                let entries = match provider {
                    ProviderId::Claude => claude_logs::parse(path),
                    ProviderId::Codex => codex_logs::parse(path),
                    ProviderId::Antigravity => Vec::new(),
                };
                (path.clone(), Cached { len: *len, mtime: *mtime, provider: *provider, entries: Arc::new(entries) })
            })
            .collect();

        for (p, c) in parsed {
            self.cache.insert(p, c);
        }
        let live: HashSet<&PathBuf> = found.iter().map(|(_, p, _, _)| p).collect();
        self.cache.retain(|p, _| live.contains(p));

        // Aggregate with global de-duplication (resumed sessions copy history).
        let mut days: BTreeMap<NaiveDate, DayAgg> = BTreeMap::new();
        let mut seen: HashSet<u64> = HashSet::new();
        for c in self.cache.values() {
            let i = c.provider.index();
            for e in c.entries.iter() {
                if e.key != 0 && !seen.insert(e.key) {
                    continue;
                }
                let Some(dt) = DateTime::from_timestamp(e.ts, 0) else { continue };
                let date = dt.with_timezone(&Local).date_naive();
                let d = days.entry(date).or_default();
                d.tokens[i].add(&e.tokens);
                d.cost[i] += e.cost.unwrap_or(0.0);
                d.requests[i] += 1;
                let m = d.models.entry((c.provider, e.model.clone())).or_default();
                m.tokens.add(&e.tokens);
                m.cost += e.cost.unwrap_or(0.0);
                m.requests += 1;
            }
        }

        Report { days, files: self.cache.len(), scan_ms: started.elapsed().as_millis(), generated_at: Some(Utc::now()), has_source }
    }
}

/// Read a file line by line without loading it all into memory.
pub(crate) fn for_each_line(path: &std::path::Path, mut f: impl FnMut(&[u8])) {
    use std::io::BufRead;
    let Ok(file) = std::fs::File::open(path) else { return };
    let mut r = std::io::BufReader::with_capacity(256 * 1024, file);
    let mut buf = Vec::with_capacity(64 * 1024);
    loop {
        buf.clear();
        match r.read_until(b'\n', &mut buf) {
            Ok(0) | Err(_) => break,
            Ok(_) => f(&buf),
        }
    }
}

pub(crate) fn contains(hay: &[u8], needle: &[u8]) -> bool {
    memchr::memmem::find(hay, needle).is_some()
}

pub(crate) fn parse_ts(s: &str) -> Option<i64> {
    DateTime::parse_from_rfc3339(s).ok().map(|t| t.timestamp())
}
