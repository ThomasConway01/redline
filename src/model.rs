//! Shared data model: what every provider reports, in one shape.

use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};

/// The AI coding tools Redline knows how to read.
/// How many providers Redline knows about. Per-provider data lives in
/// `[T; PROVIDERS]` arrays indexed by [`ProviderId::index`].
pub const PROVIDERS: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ProviderId {
    Claude,
    Codex,
    Antigravity,
}

impl ProviderId {
    pub const ALL: [ProviderId; PROVIDERS] = [ProviderId::Claude, ProviderId::Codex, ProviderId::Antigravity];

    pub fn name(self) -> &'static str {
        match self {
            ProviderId::Claude => "Claude",
            ProviderId::Codex => "Codex",
            ProviderId::Antigravity => "Antigravity",
        }
    }

    pub fn vendor(self) -> &'static str {
        match self {
            ProviderId::Claude => "Anthropic",
            ProviderId::Codex => "OpenAI",
            ProviderId::Antigravity => "Google",
        }
    }

    pub fn index(self) -> usize {
        match self {
            ProviderId::Claude => 0,
            ProviderId::Codex => 1,
            ProviderId::Antigravity => 2,
        }
    }
}

/// One rate-limit window, normalised to "percent used".
#[derive(Clone, Debug)]
pub struct Limit {
    /// Stable identifier, used for notifications (e.g. `claude.session`).
    pub id: String,
    /// Human label (e.g. "Session", "Weekly · Opus").
    pub label: String,
    /// Optional model-family group (Antigravity reports several).
    pub group: Option<String>,
    /// 0‥=100.
    pub used_pct: f32,
    pub resets_at: Option<DateTime<Utc>>,
    /// Length of the window, when known.
    pub window: Option<Duration>,
}

impl Limit {
    pub fn remaining_pct(&self) -> f32 {
        (100.0 - self.used_pct).clamp(0.0, 100.0)
    }

    /// Label including the model-family group, if any.
    pub fn full_label(&self) -> String {
        match &self.group {
            Some(g) => format!("{g} · {}", self.label),
            None => self.label.clone(),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Account {
    pub email: Option<String>,
    pub plan: Option<String>,
    pub organization: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Status {
    /// First fetch has not finished yet.
    Loading,
    Ok,
    /// The CLI is not installed / never used on this machine.
    NotInstalled,
    SignedOut,
    /// Credentials exist but are expired or rejected.
    Expired,
    Error(String),
}

impl Status {
    pub fn is_ok(&self) -> bool {
        matches!(self, Status::Ok)
    }
}

/// Everything Redline knows about one provider at one point in time.
#[derive(Clone, Debug)]
pub struct Snapshot {
    pub provider: ProviderId,
    pub status: Status,
    pub account: Account,
    pub limits: Vec<Limit>,
    /// Extra key/value facts ("Extra usage" → "Off").
    pub notes: Vec<(String, String)>,
    /// Share breakdown rows (label, percent).
    pub breakdown: Vec<(String, f32)>,
    /// Where the data came from ("OAuth usage API", "codex app-server" …).
    pub source: String,
    pub fetched_at: DateTime<Utc>,
    /// True when the numbers come from a cached / offline source.
    pub offline: bool,
}

impl Snapshot {
    pub fn new(provider: ProviderId, status: Status) -> Self {
        Self {
            provider,
            status,
            account: Account::default(),
            limits: Vec::new(),
            notes: Vec::new(),
            breakdown: Vec::new(),
            source: String::new(),
            fetched_at: Utc::now(),
            offline: false,
        }
    }

    pub fn loading(provider: ProviderId) -> Self {
        Self::new(provider, Status::Loading)
    }

    pub fn error(provider: ProviderId, msg: impl Into<String>) -> Self {
        Self::new(provider, Status::Error(msg.into()))
    }

    /// The limit that will stop you first: the highest usage.
    pub fn headline(&self) -> Option<&Limit> {
        self.limits.iter().max_by(|a, b| a.used_pct.partial_cmp(&b.used_pct).unwrap_or(std::cmp::Ordering::Equal))
    }
}

/// Token counters, normalised across providers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Tokens {
    /// Fresh (uncached) input tokens.
    pub input: u64,
    pub output: u64,
    pub cache_read: u64,
    pub cache_write: u64,
}

impl Tokens {
    pub fn total(&self) -> u64 {
        self.input + self.output + self.cache_read + self.cache_write
    }

    pub fn add(&mut self, o: &Tokens) {
        self.input += o.input;
        self.output += o.output;
        self.cache_read += o.cache_read;
        self.cache_write += o.cache_write;
    }
}
