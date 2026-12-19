//! Claude (Claude Code / claude.ai subscription).
//!
//! Live limits come from the same OAuth usage endpoint Claude Code's own
//! `/usage` screen uses, authenticated with the token Claude Code already
//! stored on this machine. Redline only *reads* that token: refreshing and
//! storing it stays Claude Code's job.

use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Duration;

use chrono::{DateTime, Utc};
use serde_json::Value;

use super::{cli, http};
use crate::config::ProviderSettings;
use crate::format;
use crate::model::{Limit, ProviderId, Snapshot, Status};

const USAGE_URL: &str = "https://api.anthropic.com/api/oauth/usage";
const PROFILE_URL: &str = "https://api.anthropic.com/api/oauth/profile";
const BETA: &str = "oauth-2025-04-20";

pub const SIGN_IN: &[&str] = &["auth", "login"];
pub const SIGN_OUT: &[&str] = &["auth", "logout"];

struct Creds {
    token: String,
    expires_at: Option<DateTime<Utc>>,
    subscription: Option<String>,
    tier: Option<String>,
}

impl Creds {
    fn expired(&self) -> bool {
        self.expires_at.is_some_and(|t| t < Utc::now() + chrono::Duration::seconds(30))
    }
}

/// Claude Code config directories, honouring `CLAUDE_CONFIG_DIR`.
pub fn config_dirs() -> Vec<PathBuf> {
    if let Ok(v) = std::env::var("CLAUDE_CONFIG_DIR") {
        let dirs: Vec<PathBuf> = v.split(',').map(str::trim).filter(|s| !s.is_empty()).map(PathBuf::from).collect();
        if !dirs.is_empty() {
            return dirs;
        }
    }
    let mut v = Vec::new();
    if let Some(h) = dirs::home_dir() {
        v.push(h.join(".claude"));
        v.push(h.join(".config").join("claude"));
    }
    v
}

fn parse_creds(json: &str) -> Option<Creds> {
    let v: Value = serde_json::from_str(json).ok()?;
    let o = v.get("claudeAiOauth")?;
    let token = o.get("accessToken")?.as_str()?.to_string();
    if token.is_empty() {
        return None;
    }
    Some(Creds {
        token,
        expires_at: o.get("expiresAt").and_then(Value::as_i64).and_then(DateTime::from_timestamp_millis),
        subscription: o.get("subscriptionType").and_then(Value::as_str).map(str::to_string),
        tier: o.get("rateLimitTier").and_then(Value::as_str).map(str::to_string),
    })
}

fn read_creds() -> Option<Creds> {
    for dir in config_dirs() {
        if let Ok(s) = std::fs::read_to_string(dir.join(".credentials.json"))
            && let Some(c) = parse_creds(&s)
        {
            return Some(c);
        }
    }
    read_keychain()
}

/// On macOS Claude Code keeps its login in the Keychain.
#[cfg(target_os = "macos")]
fn read_keychain() -> Option<Creds> {
    let out = std::process::Command::new("/usr/bin/security")
        .args(["find-generic-password", "-s", "Claude Code-credentials", "-w"])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    parse_creds(String::from_utf8_lossy(&out.stdout).trim())
}

#[cfg(not(target_os = "macos"))]
fn read_keychain() -> Option<Creds> {
    None
}

fn installed(cli_path: &Option<PathBuf>) -> bool {
    cli_path.is_some() || config_dirs().iter().any(|d| d.join("projects").is_dir())
}

/// Profile lookups are cached: identity rarely changes.
/// (token fingerprint, fetched at, email, organisation)
type ProfileCache = Option<(String, DateTime<Utc>, Option<String>, Option<String>)>;
static PROFILE: Mutex<ProfileCache> = Mutex::new(None);

fn profile(token: &str) -> (Option<String>, Option<String>) {
    let key = token.chars().rev().take(12).collect::<String>();
    if let Ok(g) = PROFILE.lock()
        && let Some((k, at, email, org)) = g.as_ref()
        && *k == key
        && Utc::now() - *at < chrono::Duration::minutes(30)
    {
        return (email.clone(), org.clone());
    }
    let auth = format!("Bearer {token}");
    let (email, org) = match http::get(PROFILE_URL, &[("Authorization", &auth), ("anthropic-beta", BETA)]) {
        Ok((200, body)) => {
            let v: Value = serde_json::from_str(&body).unwrap_or_default();
            (
                v.pointer("/account/email").and_then(Value::as_str).map(str::to_string),
                v.pointer("/organization/name").and_then(Value::as_str).map(str::to_string),
            )
        }
        _ => (None, None),
    };
    if let Ok(mut g) = PROFILE.lock() {
        *g = Some((key, Utc::now(), email.clone(), org.clone()));
    }
    (email, org)
}

pub fn fetch(settings: &ProviderSettings) -> Snapshot {
    let id = ProviderId::Claude;
    let cli_path = cli::find("claude", &settings.cli_path);
    let mut creds = read_creds();

    let Some(c) = &creds else {
        let status = if installed(&cli_path) { Status::SignedOut } else { Status::NotInstalled };
        return Snapshot::new(id, status);
    };

    // An expired access token is refreshed by Claude Code itself; nudge it
    // with a cheap, token-free status call and read the file again.
    if c.expired()
        && let Some(path) = &cli_path
    {
        let mut cmd = cli::command(path);
        cmd.args(["auth", "status", "--json"]);
        let _ = cli::run(cmd, Duration::from_secs(25));
        creds = read_creds();
    }
    let Some(c) = creds else { return Snapshot::new(id, Status::SignedOut) };
    if c.expired() {
        let mut s = Snapshot::new(id, Status::Expired);
        s.notes.push(("Hint".into(), "Open Claude Code once to refresh your session".into()));
        return s;
    }

    let auth = format!("Bearer {}", c.token);
    let ua = "claude-cli/2 (external, redline)";
    let (code, body) = match http::get(
        USAGE_URL,
        &[("Authorization", &auth), ("anthropic-beta", BETA), ("User-Agent", ua), ("Accept", "application/json")],
    ) {
        Ok(r) => r,
        Err(e) => return Snapshot::error(id, e),
    };
    match code {
        200 => {}
        401 => return Snapshot::new(id, Status::Expired),
        403 => return Snapshot::error(id, "This login can't read usage. Sign in again with a Claude subscription."),
        429 => return Snapshot::error(id, "Rate limited by Anthropic, will retry"),
        c => return Snapshot::error(id, format!("Usage API returned HTTP {c}")),
    }
    let v: Value = match serde_json::from_str(&body) {
        Ok(v) => v,
        Err(e) => return Snapshot::error(id, format!("Unexpected response: {e}")),
    };

    let mut snap = parse_usage(&v);
    snap.source = "Claude OAuth usage API".into();

    let (email, org) = profile(&c.token);
    snap.account.email = email;
    snap.account.organization = org;
    snap.account.plan = plan_label(c.subscription.as_deref(), c.tier.as_deref());
    snap
}

fn plan_label(sub: Option<&str>, tier: Option<&str>) -> Option<String> {
    let base = format::plan_name(sub?);
    // `default_claude_max_20x` → "Max 20x"
    if let Some(t) = tier
        && let Some(mult) = t.rsplit('_').next().filter(|m| m.ends_with('x') && m[..m.len() - 1].chars().all(|c| c.is_ascii_digit()))
    {
        return Some(format!("{base} {mult}"));
    }
    Some(base)
}

fn window(v: &Value, id: &str, label: &str, mins: i64) -> Option<Limit> {
    if v.is_null() {
        return None;
    }
    let used = v.get("utilization_precise").and_then(Value::as_f64).or_else(|| v.get("utilization").and_then(Value::as_f64))?;
    Some(Limit {
        id: id.into(),
        label: label.into(),
        group: None,
        used_pct: used.clamp(0.0, 100.0) as f32,
        resets_at: v.get("resets_at").and_then(Value::as_str).and_then(parse_time),
        window: Some(chrono::Duration::minutes(mins)),
    })
}

fn parse_time(s: &str) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(s).ok().map(|t| t.with_timezone(&Utc))
}

/// Turn the usage JSON into a snapshot. Public for tests.
pub fn parse_usage(v: &Value) -> Snapshot {
    let mut s = Snapshot::new(ProviderId::Claude, Status::Ok);
    let weekly = if v["seven_day"].is_null() { &v["seven_day_oauth_apps"] } else { &v["seven_day"] };
    s.limits.extend(
        [
            window(&v["five_hour"], "claude.session", "Session", 300),
            window(weekly, "claude.weekly", "Weekly · all models", 10_080),
            window(&v["seven_day_opus"], "claude.weekly.opus", "Weekly · Opus", 10_080),
            window(&v["seven_day_sonnet"], "claude.weekly.sonnet", "Weekly · Sonnet", 10_080),
            window(&v["seven_day_cowork"], "claude.weekly.cowork", "Weekly · Cowork", 10_080),
        ]
        .into_iter()
        .flatten(),
    );

    // Newer structured list: pick up any model-scoped weekly limits.
    if let Some(list) = v["limits"].as_array() {
        for l in list {
            if l["kind"].as_str() != Some("weekly_scoped") {
                continue;
            }
            let scope = l["scope"]
                .as_str()
                .map(str::to_string)
                .or_else(|| l["scope"]["display_name"].as_str().map(str::to_string))
                .unwrap_or_else(|| "Model".into());
            let label = format!("Weekly · {scope}");
            if s.limits.iter().any(|x| x.label == label) {
                continue;
            }
            let used = l["percent_precise"].as_f64().or_else(|| l["percent"].as_f64());
            if let Some(used) = used {
                s.limits.push(Limit {
                    id: format!("claude.weekly.{}", scope.to_lowercase().replace(' ', "_")),
                    label,
                    group: None,
                    used_pct: used.clamp(0.0, 100.0) as f32,
                    resets_at: l["resets_at"].as_str().and_then(parse_time),
                    window: Some(chrono::Duration::minutes(10_080)),
                });
            }
        }
    }

    let extra = &v["extra_usage"];
    if extra.is_object() {
        if extra["is_enabled"].as_bool() == Some(true) {
            let dp = extra["decimal_places"].as_i64().unwrap_or(2) as i32;
            let scale = 10f64.powi(dp);
            let used = extra["used_credits"].as_f64().unwrap_or(0.0) / scale;
            let value = match extra["monthly_limit"].as_f64() {
                Some(lim) => format!("{} of {}", format::usd(used), format::usd(lim / scale)),
                None => format!("{} used", format::usd(used)),
            };
            s.notes.push(("Extra usage".into(), value));
        } else {
            s.notes.push(("Extra usage".into(), "Off".into()));
        }
    }

    if let Some(rows) = v["seven_day_breakdown"]["rows"].as_array() {
        for r in rows {
            if let (Some(name), Some(p)) = (r["display_name"].as_str(), r["percent"].as_f64()) {
                s.breakdown.push((name.to_string(), p as f32));
            }
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_usage_payload() {
        let v: Value = serde_json::from_str(
            r#"{
            "five_hour":{"utilization":7.0,"utilization_precise":6.4,"resets_at":"2026-12-19T20:50:00+00:00"},
            "seven_day":{"utilization":11.0,"resets_at":"2026-12-22T01:00:00+00:00"},
            "seven_day_opus":null,
            "extra_usage":{"is_enabled":false},
            "limits":[{"kind":"weekly_scoped","scope":"Fable","percent":40,"resets_at":"2026-12-22T01:00:00+00:00"}],
            "seven_day_breakdown":{"rows":[{"display_name":"Claude Code","percent":91},{"display_name":"Chats","percent":9}]}
        }"#,
        )
        .unwrap();
        let s = parse_usage(&v);
        assert_eq!(s.limits.len(), 3);
        assert!((s.limits[0].used_pct - 6.4).abs() < 1e-4);
        assert_eq!(s.limits[2].label, "Weekly · Fable");
        assert_eq!(s.headline().unwrap().label, "Weekly · Fable");
        assert_eq!(s.breakdown.len(), 2);
        assert_eq!(s.notes[0].1, "Off");
    }

    #[test]
    fn plan_labels() {
        assert_eq!(plan_label(Some("max"), Some("default_claude_max_20x")).unwrap(), "Max 20x");
        assert_eq!(plan_label(Some("pro"), Some("default_claude_ai")).unwrap(), "Pro");
        assert!(plan_label(None, None).is_none());
    }
}
