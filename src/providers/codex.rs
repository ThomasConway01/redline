//! OpenAI Codex.
//!
//! Live limits come from Codex's own JSON-RPC server (`codex app-server`,
//! methods `account/read` + `account/rateLimits/read`). The CLI owns its
//! credentials and refreshes them itself, so Redline never touches tokens.
//! When the CLI can't be reached, Redline falls back to the last rate-limit
//! snapshot Codex wrote into its local session logs.

use std::io::{BufRead, BufReader, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use chrono::{DateTime, Utc};
use serde_json::{Value, json};

use super::cli;
use crate::config::ProviderSettings;
use crate::format;
use crate::model::{Limit, ProviderId, Snapshot, Status};

pub const SIGN_IN: &[&str] = &["login"];
pub const SIGN_OUT: &[&str] = &["logout"];

pub fn codex_home() -> Option<PathBuf> {
    if let Ok(h) = std::env::var("CODEX_HOME")
        && !h.trim().is_empty()
    {
        return Some(PathBuf::from(h));
    }
    dirs::home_dir().map(|h| h.join(".codex"))
}

/// All rollout logs, newest first.
pub fn session_files() -> Vec<(PathBuf, std::fs::Metadata)> {
    let mut out = Vec::new();
    if let Some(home) = codex_home() {
        for sub in ["sessions", "archived_sessions"] {
            collect_jsonl(&home.join(sub), &mut out, 0);
        }
    }
    out.sort_by_key(|(_, m)| std::cmp::Reverse(m.modified().ok()));
    out
}

pub fn collect_jsonl(dir: &Path, out: &mut Vec<(PathBuf, std::fs::Metadata)>, depth: usize) {
    if depth > 6 {
        return;
    }
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let Ok(meta) = e.metadata() else { continue };
        let p = e.path();
        if meta.is_dir() {
            collect_jsonl(&p, out, depth + 1);
        } else if p.extension().is_some_and(|x| x == "jsonl") {
            out.push((p, meta));
        }
    }
}

/// Prefer the native binary over the npm `.cmd` shim on Windows: it starts
/// faster and can be shut down cleanly.
fn resolve(settings: &ProviderSettings) -> Option<PathBuf> {
    let found = cli::find("codex", &settings.cli_path)?;
    if cfg!(windows) && found.extension().is_some_and(|e| e.eq_ignore_ascii_case("cmd")) {
        let base = found.parent()?.join("node_modules").join("@openai").join("codex");
        let (pkg, triple) = if cfg!(target_arch = "aarch64") {
            ("codex-win32-arm64", "aarch64-pc-windows-msvc")
        } else {
            ("codex-win32-x64", "x86_64-pc-windows-msvc")
        };
        for p in [
            base.join("node_modules").join("@openai").join(pkg).join("vendor").join(triple).join("codex").join("codex.exe"),
            base.join("vendor").join(triple).join("codex").join("codex.exe"),
        ] {
            if p.is_file() {
                return Some(p);
            }
        }
    }
    Some(found)
}

pub fn fetch(settings: &ProviderSettings) -> Snapshot {
    let id = ProviderId::Codex;
    let Some(path) = resolve(settings) else {
        return from_logs().unwrap_or_else(|| Snapshot::new(id, Status::NotInstalled));
    };
    match rpc(&path) {
        Ok(s) => s,
        Err(RpcError::SignedOut) => Snapshot::new(id, Status::SignedOut),
        Err(RpcError::Expired) => Snapshot::new(id, Status::Expired),
        Err(RpcError::Other(e)) => match from_logs() {
            Some(mut s) => {
                s.notes.push(("Live read".into(), e));
                s
            }
            None => Snapshot::error(id, e),
        },
    }
}

enum RpcError {
    SignedOut,
    Expired,
    Other(String),
}

fn rpc(path: &Path) -> Result<Snapshot, RpcError> {
    let mut cmd = cli::command(path);
    cmd.args(["-s", "read-only", "-a", "never", "app-server"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .current_dir(std::env::temp_dir());
    let mut child = cmd.spawn().map_err(|e| RpcError::Other(format!("could not start codex: {e}")))?;
    let mut stdin = child.stdin.take().ok_or_else(|| RpcError::Other("no stdin".into()))?;
    let stdout = child.stdout.take().ok_or_else(|| RpcError::Other("no stdout".into()))?;

    let (tx, rx) = mpsc::channel::<Value>();
    std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines() {
            let Ok(line) = line else { break };
            if let Ok(v) = serde_json::from_str::<Value>(&line)
                && tx.send(v).is_err()
            {
                break;
            }
        }
    });

    let result = (|| {
        let mut send = |v: Value| -> Result<(), RpcError> {
            writeln!(stdin, "{v}").and_then(|_| stdin.flush()).map_err(|e| RpcError::Other(format!("codex closed: {e}")))
        };
        let init = json!({"id": 1, "method": "initialize",
            "params": {"clientInfo": {"name": "redline", "version": env!("CARGO_PKG_VERSION")}}});
        send(init)?;
        wait_for(&rx, 1, Duration::from_secs(15))?;
        send(json!({"method": "initialized", "params": {}}))?;
        send(json!({"id": 2, "method": "account/read", "params": {}}))?;
        send(json!({"id": 3, "method": "account/rateLimits/read", "params": {}}))?;
        let account = wait_for(&rx, 2, Duration::from_secs(15))?;
        let limits = wait_for(&rx, 3, Duration::from_secs(15));
        Ok((account, limits))
    })();

    drop(stdin); // EOF asks app-server to exit
    let deadline = Instant::now() + Duration::from_millis(800);
    while Instant::now() < deadline {
        if let Ok(Some(_)) = child.try_wait() {
            break;
        }
        std::thread::sleep(Duration::from_millis(40));
    }
    if let Ok(None) = child.try_wait() {
        cli::kill_tree(&mut child);
    }

    let (account, limits) = result?;
    let acct = &account["result"]["account"];
    if acct.is_null() {
        return Err(RpcError::SignedOut);
    }
    let limits = limits?;
    if let Some(err) = limits.get("error") {
        let msg = err["message"].as_str().unwrap_or("rate limit read failed").to_string();
        let low = msg.to_lowercase();
        if low.contains("expired") || low.contains("401") || low.contains("sign in") || low.contains("log in") {
            return Err(RpcError::Expired);
        }
        return Err(RpcError::Other(msg));
    }

    let mut snap = parse_rate_limits(&limits["result"]);
    snap.source = "codex app-server".into();
    snap.account.email = acct["email"].as_str().map(str::to_string);
    let plan = limits["result"]["rateLimits"]["planType"].as_str().or_else(|| acct["planType"].as_str());
    snap.account.plan = plan.map(format::plan_name);
    if acct["type"].as_str() == Some("apiKey") {
        snap.account.plan = Some("API key".into());
        snap.notes.push(("Billing".into(), "API key: pay-as-you-go, no plan limits".into()));
    }
    Ok(snap)
}

fn wait_for(rx: &mpsc::Receiver<Value>, id: i64, timeout: Duration) -> Result<Value, RpcError> {
    let deadline = Instant::now() + timeout;
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(RpcError::Other("codex app-server did not answer in time".into()));
        }
        match rx.recv_timeout(left) {
            Ok(v) if v["id"].as_i64() == Some(id) => return Ok(v),
            Ok(_) => continue, // notifications
            Err(mpsc::RecvTimeoutError::Timeout) => {
                return Err(RpcError::Other("codex app-server did not answer in time".into()));
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                return Err(RpcError::Other("codex app-server exited early".into()));
            }
        }
    }
}

/// Parse `account/rateLimits/read` output. Public for tests.
pub fn parse_rate_limits(result: &Value) -> Snapshot {
    let mut s = Snapshot::new(ProviderId::Codex, Status::Ok);
    let mut sets: Vec<(String, &Value)> = Vec::new();
    if let Some(map) = result["rateLimitsByLimitId"].as_object() {
        for (k, v) in map {
            sets.push((k.clone(), v));
        }
    }
    if sets.is_empty() && result["rateLimits"].is_object() {
        sets.push(("codex".into(), &result["rateLimits"]));
    }
    // Main "codex" bucket first.
    sets.sort_by_key(|(k, _)| (k != "codex", k.clone()));

    for (key, rl) in sets {
        let group = (key != "codex").then(|| rl["limitName"].as_str().map(str::to_string).unwrap_or_else(|| key.clone()));
        for slot in ["primary", "secondary"] {
            let w = &rl[slot];
            let Some(used) = w["usedPercent"].as_f64() else { continue };
            let mins = w["windowDurationMins"].as_i64();
            s.limits.push(Limit {
                id: format!("codex.{key}.{slot}"),
                label: window_label(mins),
                group: group.clone(),
                used_pct: used.clamp(0.0, 100.0) as f32,
                resets_at: w["resetsAt"].as_i64().and_then(|t| DateTime::from_timestamp(t, 0)),
                window: mins.map(chrono::Duration::minutes),
            });
        }
        if key == "codex" {
            push_credits(&mut s, &rl["credits"], "hasCredits");
        }
    }
    s
}

fn window_label(mins: Option<i64>) -> String {
    match mins {
        Some(300) => "Session".into(),
        Some(m) => format::window_name(m),
        None => "Usage".into(),
    }
}

fn push_credits(s: &mut Snapshot, c: &Value, has_key: &str) {
    if c.is_null() {
        return;
    }
    if c["unlimited"].as_bool() == Some(true) {
        s.notes.push(("Credits".into(), "Unlimited".into()));
    } else if c[has_key].as_bool() == Some(true) {
        let bal = c["balance"].as_str().map(str::to_string).or_else(|| c["balance"].as_f64().map(|b| format!("{b:.2}")));
        s.notes.push(("Credits".into(), bal.unwrap_or_else(|| "Available".into())));
    }
}

/// Offline fallback: the last `rate_limits` block Codex logged.
fn from_logs() -> Option<Snapshot> {
    for (path, _) in session_files().into_iter().take(4) {
        if let Some(s) = last_rate_limits(&path) {
            return Some(s);
        }
    }
    None
}

fn last_rate_limits(path: &Path) -> Option<Snapshot> {
    let mut f = std::fs::File::open(path).ok()?;
    let len = f.metadata().ok()?.len();
    let start = len.saturating_sub(4 * 1024 * 1024);
    f.seek(SeekFrom::Start(start)).ok()?;
    let mut buf = Vec::new();
    f.read_to_end(&mut buf).ok()?;
    let text = String::from_utf8_lossy(&buf);
    for line in text.lines().rev() {
        if !line.contains("\"rate_limits\"") || !line.contains("\"token_count\"") {
            continue;
        }
        let Ok(v) = serde_json::from_str::<Value>(line) else { continue };
        let rl = &v["payload"]["rate_limits"];
        if !rl.is_object() {
            continue;
        }
        let logged_at = v["timestamp"].as_str().and_then(|t| DateTime::parse_from_rfc3339(t).ok()).map(|t| t.with_timezone(&Utc));
        let mut s = Snapshot::new(ProviderId::Codex, Status::Ok);
        for slot in ["primary", "secondary"] {
            let w = &rl[slot];
            let Some(used) = w["used_percent"].as_f64() else { continue };
            let mins = w["window_minutes"].as_i64();
            let resets_at = w["resets_at"].as_i64().and_then(|t| DateTime::from_timestamp(t, 0)).or_else(|| {
                let secs = w["resets_in_seconds"].as_i64()?;
                Some(logged_at? + chrono::Duration::seconds(secs))
            });
            // Window already rolled over since the log was written.
            let (used, resets_at) = match resets_at {
                Some(t) if t < Utc::now() => (0.0, None),
                other => (used, other),
            };
            s.limits.push(Limit {
                id: format!("codex.codex.{slot}"),
                label: window_label(mins),
                group: None,
                used_pct: used.clamp(0.0, 100.0) as f32,
                resets_at,
                window: mins.map(chrono::Duration::minutes),
            });
        }
        push_credits(&mut s, &rl["credits"], "has_credits");
        s.account.plan = rl["plan_type"].as_str().map(format::plan_name);
        s.source = "Codex session logs (offline)".into();
        s.offline = true;
        if let Some(t) = logged_at {
            s.fetched_at = t;
        }
        return Some(s);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_app_server_limits() {
        let v: Value = serde_json::from_str(
            r#"{"rateLimits":{"limitId":"codex","primary":{"usedPercent":46,"windowDurationMins":300,"resetsAt":1800292185},
                 "secondary":{"usedPercent":12,"windowDurationMins":10080,"resetsAt":1800592185},
                 "credits":{"hasCredits":false,"unlimited":false,"balance":null},"planType":"plus"},
               "rateLimitsByLimitId":{"codex":{"limitId":"codex","primary":{"usedPercent":46,"windowDurationMins":300,"resetsAt":1800292185},
                 "secondary":{"usedPercent":12,"windowDurationMins":10080,"resetsAt":1800592185},
                 "credits":{"hasCredits":false,"unlimited":false,"balance":null}},
                 "gpt_mini":{"limitId":"gpt_mini","limitName":"GPT-5 mini","primary":{"usedPercent":3,"windowDurationMins":300}}}}"#,
        )
        .unwrap();
        let s = parse_rate_limits(&v);
        assert_eq!(s.limits.len(), 3);
        assert_eq!(s.limits[0].label, "Session");
        assert_eq!(s.limits[1].label, "Weekly");
        assert_eq!(s.limits[2].group.as_deref(), Some("GPT-5 mini"));
        assert!(s.notes.is_empty());
    }
}
