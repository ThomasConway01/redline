//! Google Antigravity.
//!
//! Uses the documented `agy usage --json` command (agy ≥ 1.5.22), which runs
//! with agy's own signed-in account. No Google credentials are read,
//! copied or replayed by Redline, as Antigravity's terms require.

use std::time::Duration;

use chrono::{DateTime, Utc};
use serde_json::Value;

use super::cli;
use crate::config::ProviderSettings;
use crate::model::{Limit, ProviderId, Snapshot, Status};

pub const SIGN_IN: &[&str] = &["login"];
pub const SIGN_OUT: &[&str] = &["logout"];

pub fn fetch(settings: &ProviderSettings) -> Snapshot {
    let id = ProviderId::Antigravity;
    let Some(path) = cli::find("agy", &settings.cli_path) else {
        return Snapshot::new(id, Status::NotInstalled);
    };

    // Private scratch dir so agy never treats a random folder as a project.
    let work = std::env::temp_dir().join("redline-agy");
    let _ = std::fs::create_dir_all(&work);

    let mut cmd = cli::command(&path);
    cmd.args(["usage", "--json"])
        .current_dir(&work)
        .env("AGY_CLI_DISABLE_AUTO_UPDATE", "true") // agy ignores "1"
        .env("NO_BROWSER", "1");
    #[cfg(unix)]
    cmd.env("BROWSER", "/usr/bin/false");

    let out = match cli::run(cmd, Duration::from_secs(60)) {
        Ok(o) => o,
        Err(e) => return Snapshot::error(id, format!("agy: {e}")),
    };

    let combined = format!("{}\n{}", out.stdout, out.stderr);
    if needs_sign_in(&combined) {
        return Snapshot::new(id, Status::SignedOut);
    }
    let json = out
        .stdout
        .lines()
        .rev()
        .find_map(|l| serde_json::from_str::<Value>(l.trim()).ok())
        .or_else(|| serde_json::from_str::<Value>(out.stdout.trim()).ok());
    let Some(v) = json else {
        let msg = if combined.to_lowercase().contains("unknown command") || combined.contains("flag provided but not defined") {
            "Update agy to v1.5.22 or later (`agy update`)".to_string()
        } else if !out.success {
            first_line(&combined).unwrap_or_else(|| "agy usage failed".into())
        } else {
            "agy returned no usage data".into()
        };
        return Snapshot::error(id, msg);
    };
    let mut s = parse_usage(&v);
    if s.limits.is_empty() {
        if v["response"].as_str().is_some_and(needs_sign_in) {
            return Snapshot::new(id, Status::SignedOut);
        }
        return Snapshot::error(id, "No quota groups reported (API-key logins have no quota)");
    }
    s.source = "agy usage --json".into();
    s
}

fn needs_sign_in(text: &str) -> bool {
    let t = text.to_lowercase();
    ["select login method", "keyring auth: timed out", "please log in", "please sign in", "run `agy login`", "not logged in"]
        .iter()
        .any(|m| t.contains(m))
}

fn first_line(s: &str) -> Option<String> {
    s.lines().map(str::trim).find(|l| !l.is_empty()).map(|l| l.chars().take(160).collect())
}

fn f(v: &Value, snake: &str, camel: &str) -> Option<f64> {
    v.get(snake).and_then(Value::as_f64).or_else(|| v.get(camel).and_then(Value::as_f64))
}

fn s<'a>(v: &'a Value, snake: &str, camel: &str) -> Option<&'a str> {
    v.get(snake).and_then(Value::as_str).or_else(|| v.get(camel).and_then(Value::as_str))
}

/// Parse `agy usage --json`. Accepts `command.data.groups` or a bare `groups`.
pub fn parse_usage(v: &Value) -> Snapshot {
    let mut snap = Snapshot::new(ProviderId::Antigravity, Status::Ok);
    let groups = v.pointer("/command/data/groups").or_else(|| v.get("groups")).and_then(Value::as_array);
    for g in groups.into_iter().flatten() {
        let gname = g["name"].as_str().unwrap_or("Models").to_string();
        let short = short_group(&gname);
        if let Some(desc) = g["description"].as_str()
            && let Some(models) = desc.strip_prefix("Models within this group: ")
        {
            snap.notes.push((short.clone(), models.trim_end_matches('.').to_string()));
        }
        for b in g["buckets"].as_array().into_iter().flatten() {
            let Some(remaining) = f(b, "remaining_fraction", "remainingFraction") else { continue };
            let window = s(b, "window", "window").unwrap_or("");
            let (label, mins) = match window {
                "5h" => ("Session".to_string(), Some(300)),
                "weekly" => ("Weekly".to_string(), Some(10_080)),
                "daily" => ("Daily".to_string(), Some(1_440)),
                other => (b["name"].as_str().unwrap_or(other).replace(" Remaining", ""), None),
            };
            let id = s(b, "id", "id").unwrap_or(window).to_string();
            snap.limits.push(Limit {
                id: format!("antigravity.{id}"),
                label,
                group: Some(short.clone()),
                used_pct: ((1.0 - remaining) * 100.0).clamp(0.0, 100.0) as f32,
                resets_at: s(b, "reset_time", "resetTime")
                    .and_then(|t| DateTime::parse_from_rfc3339(t).ok())
                    .map(|t| t.with_timezone(&Utc)),
                window: mins.map(chrono::Duration::minutes),
            });
        }
    }
    snap
}

fn short_group(name: &str) -> String {
    match name {
        "Gemini Models" => "Gemini".into(),
        "Claude and GPT models" => "Claude & GPT".into(),
        other => other.trim_end_matches(" Models").trim_end_matches(" models").to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_agy_usage() {
        let v: Value = serde_json::from_str(
            r#"{"status":"SUCCESS","command":{"name":"usage","data":{"groups":[
            {"name":"Gemini Models","description":"Models within this group: Gemini Neon, Gemini Carbon",
             "buckets":[{"id":"gemini-weekly","name":"Weekly Limit Remaining","window":"weekly","remaining_fraction":0.53,"reset_time":"2026-12-20T20:03:00Z"},
                        {"id":"gemini-5h","name":"Five Hour Limit Remaining","window":"5h","remaining_fraction":0.69,"reset_time":"2026-12-19T21:24:50Z"}]},
            {"name":"Claude and GPT models","buckets":[{"id":"3p-weekly","window":"weekly","remaining_fraction":1},{"id":"3p-5h","window":"5h"}]}]}}}"#,
        )
        .unwrap();
        let s = parse_usage(&v);
        assert_eq!(s.limits.len(), 3, "bucket without a fraction is unknown, not zero");
        assert!((s.limits[0].used_pct - 47.0).abs() < 0.01);
        assert_eq!(s.limits[1].label, "Session");
        assert_eq!(s.limits[2].group.as_deref(), Some("Claude & GPT"));
        assert!(s.limits[2].resets_at.is_none());
        assert_eq!(s.notes[0].1, "Gemini Neon, Gemini Carbon");
    }

    #[test]
    fn detects_sign_in_prompt() {
        assert!(needs_sign_in("Select login method:"));
        assert!(!needs_sign_in("Gemini Models\tWeekly Limit Remaining\t53%"));
    }
}
