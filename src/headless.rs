//! Modes without a window:
//!
//! * `redline --json`: print live usage once and exit (scripts, status bars).
//! * `redline mcp`: a Model Context Protocol server on stdio, so AI agents
//!   (Claude Code, Codex, Cursor, …) can check their own rate limits.
//!
//! See `docs/MCP.md` for client setup.

use std::io::{BufRead, Write};
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::api::{self, Shared};
use crate::config::Config;
use crate::demo;
use crate::format;
use crate::history::{Report, Scanner};
use crate::model::{ProviderId, Snapshot, Status};
use crate::providers;
use crate::theme;

/// Fetch every enabled provider in parallel.
fn fetch_all(cfg: &Config) -> Vec<Snapshot> {
    let handles: Vec<_> = ProviderId::ALL
        .into_iter()
        .map(|id| {
            let settings = cfg.provider(id).clone();
            std::thread::spawn(move || if settings.enabled { providers::fetch(id, &settings) } else { Snapshot::loading(id) })
        })
        .collect();
    handles.into_iter().zip(ProviderId::ALL).map(|(h, id)| h.join().unwrap_or_else(|_| Snapshot::error(id, "internal error"))).collect()
}

fn shared(cfg: &Config, demo: bool) -> Shared {
    let snaps = if demo { demo::snapshots().to_vec() } else { fetch_all(cfg) };
    Shared {
        snaps,
        enabled: ProviderId::ALL.map(|p| demo || cfg.provider(p).enabled),
        history: Arc::new(Report::default()),
        history_ready: false,
        palette: theme::by_id(&cfg.theme),
        warn_at: cfg.warn_at,
        critical_at: cfg.critical_at,
        demo,
    }
}

/// `redline --json`
pub fn print_json(demo: bool) -> i32 {
    let cfg = Config::load();
    let out = api::usage_json(&shared(&cfg, demo));
    println!("{}", serde_json::to_string_pretty(&out).unwrap_or_default());
    0
}

// ------------------------------------------------------------------- MCP

/// Protocol revisions this server speaks (newest first). The tool surface is
/// small and identical across them.
const PROTOCOLS: [&str; 4] = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];

const INSTRUCTIONS: &str = "Redline reports the user's AI coding subscription limits (Claude Code, OpenAI Codex, Google Antigravity). \
Call get_usage_limits before starting long or expensive work to see how much of each 5-hour and weekly window is left and when it resets. \
Call get_usage_history for token usage and API-equivalent cost over recent days.";

fn tools() -> Value {
    json!([
        {
            "name": "get_usage_limits",
            "title": "Get AI usage limits",
            "description": "Live rate-limit usage for the user's AI coding subscriptions: Claude (Claude Code), Codex (OpenAI) and Antigravity (Google). \
    For every window (5-hour session, weekly, per-model) it returns percent used, percent remaining and when it resets. \
    Use it to decide whether there is enough headroom before a long task, or to tell the user when a limit resets.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "provider": {
                        "type": "string",
                        "enum": ["claude", "codex", "antigravity"],
                        "description": "Only this provider. Omit for all of them."
                    }
                },
                "additionalProperties": false
            },
            "annotations": { "readOnlyHint": true, "openWorldHint": false }
        },
        {
            "name": "get_usage_history",
            "title": "Get token usage history",
            "description": "Token usage over recent days from the local Claude Code and Codex logs on this computer: totals, tokens per day, top models and the estimated cost at public API prices. Nothing is uploaded.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "days": { "type": "integer", "minimum": 1, "maximum": 365, "description": "How many days back, including today. Default 7." }
                },
                "additionalProperties": false
            },
            "annotations": { "readOnlyHint": true, "openWorldHint": false }
        }
    ])
}

fn usage_text(s: &Shared, only: Option<ProviderId>) -> String {
    let mut out = Vec::new();
    for snap in s.snaps.iter().filter(|x| only.is_none_or(|p| p == x.provider)) {
        let name = match &snap.account.plan {
            Some(plan) => format!("{} ({plan})", snap.provider.name()),
            None => snap.provider.name().to_string(),
        };
        let line = match &snap.status {
            _ if !s.enabled[snap.provider.index()] => "disabled in Redline settings".to_string(),
            Status::Ok if snap.limits.is_empty() => "signed in, no limits reported".to_string(),
            Status::Ok => snap
                .limits
                .iter()
                .map(|l| {
                    let reset = l.resets_at.map(|t| format!(", resets in {}", format::until(t))).unwrap_or_default();
                    format!("{} {:.0}% used{reset}", l.full_label(), l.used_pct)
                })
                .collect::<Vec<_>>()
                .join("; "),
            Status::SignedOut | Status::Expired => {
                format!(
                    "signed out (the user can run `{}`)",
                    std::iter::once(providers::meta(snap.provider).cli)
                        .chain(providers::meta(snap.provider).sign_in.iter().copied())
                        .collect::<Vec<_>>()
                        .join(" ")
                )
            }
            Status::NotInstalled => format!("CLI not installed ({})", providers::meta(snap.provider).install_url),
            Status::Loading => "not checked".to_string(),
            Status::Error(e) => format!("error: {e}"),
        };
        out.push(format!("- {name}: {line}"));
    }
    out.join("\n")
}

struct Mcp {
    cfg: Config,
    demo: bool,
    usage: Option<(Instant, Shared)>,
    scanner: Scanner,
    history: Option<(Instant, Arc<Report>)>,
}

impl Mcp {
    fn usage(&mut self) -> &Shared {
        let stale = self.usage.as_ref().is_none_or(|(t, _)| t.elapsed() > Duration::from_secs(30));
        if stale {
            self.usage = Some((Instant::now(), shared(&self.cfg, self.demo)));
        }
        &self.usage.as_ref().expect("just set").1
    }

    fn history(&mut self) -> Arc<Report> {
        if self.demo {
            return Arc::new(demo::history());
        }
        let stale = self.history.as_ref().is_none_or(|(t, _)| t.elapsed() > Duration::from_secs(60));
        if stale {
            self.history = Some((Instant::now(), Arc::new(self.scanner.scan())));
        }
        self.history.as_ref().expect("just set").1.clone()
    }

    fn call(&mut self, params: &Value) -> Result<Value, (i64, String)> {
        let args = &params["arguments"];
        match params["name"].as_str().unwrap_or_default() {
            "get_usage_limits" => {
                let only = match args["provider"].as_str() {
                    Some(p) => Some(
                        ProviderId::ALL
                            .into_iter()
                            .find(|x| x.name().eq_ignore_ascii_case(p))
                            .ok_or((-32602, format!("unknown provider `{p}`")))?,
                    ),
                    None => None,
                };
                let s = self.usage();
                let mut data = api::usage_json(s);
                if let (Some(p), Some(list)) = (only, data["providers"].as_array_mut()) {
                    list.retain(|x| x["id"] == api::provider_slug(p));
                }
                let text = format!("{}\n\n```json\n{}\n```", usage_text(s, only), serde_json::to_string_pretty(&data).unwrap_or_default());
                Ok(json!({ "content": [{ "type": "text", "text": text }], "structuredContent": data, "isError": false }))
            }
            "get_usage_history" => {
                let days = args["days"].as_u64().unwrap_or(7).clamp(1, 365) as u32;
                let h = self.history();
                let sum = h.summary(Some(days), None);
                let models: Vec<Value> = sum
                    .models
                    .iter()
                    .take(10)
                    .map(|(p, m, a)| json!({ "provider": api::provider_slug(*p), "model": m, "tokens": a.tokens.total(), "requests": a.requests, "api_value_usd": (a.cost * 100.0).round() / 100.0 }))
                    .collect();
                let per_day: Vec<Value> = h
                    .series(days, None)
                    .into_iter()
                    .map(|(d, toks, cost)| json!({ "date": d.to_string(), "tokens": toks.iter().sum::<u64>(), "api_value_usd": (cost * 100.0).round() / 100.0 }))
                    .collect();
                let data = json!({
                    "days": days,
                    "tokens": sum.total_tokens(),
                    "requests": sum.total_requests(),
                    "api_value_usd": (sum.total_cost() * 100.0).round() / 100.0,
                    "active_days": sum.active_days,
                    "streak_days": h.streak(),
                    "top_models": models,
                    "per_day": per_day,
                });
                let text = format!(
                    "Last {days} day(s): {} tokens across {} requests on {} active day(s); about ${:.2} at API prices (Claude only). Current streak: {} day(s).\n\n```json\n{}\n```",
                    format::tokens(sum.total_tokens()),
                    format::thousands(sum.total_requests() as u64),
                    sum.active_days,
                    sum.total_cost(),
                    h.streak(),
                    serde_json::to_string_pretty(&data).unwrap_or_default()
                );
                Ok(json!({ "content": [{ "type": "text", "text": text }], "structuredContent": data, "isError": false }))
            }
            other => Err((-32602, format!("unknown tool `{other}`"))),
        }
    }
}

/// `redline mcp`: newline-delimited JSON-RPC 2.0 over stdin/stdout.
/// Anything human-readable goes to stderr so stdout stays pure protocol.
pub fn mcp(demo: bool) -> i32 {
    let mut server = Mcp { cfg: Config::load(), demo, usage: None, scanner: Scanner::default(), history: None };
    let stdin = std::io::stdin();
    let mut stdout = std::io::stdout();
    eprintln!("redline {} MCP server ready (stdio)", crate::VERSION);
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        if line.trim().is_empty() {
            continue;
        }
        let reply = match serde_json::from_str::<Value>(&line) {
            Ok(msg) => handle(&mut server, &msg),
            Err(e) => Some(json!({ "jsonrpc": "2.0", "id": null, "error": { "code": -32700, "message": format!("parse error: {e}") } })),
        };
        if let Some(r) = reply
            && writeln!(stdout, "{r}").and_then(|_| stdout.flush()).is_err()
        {
            break;
        }
    }
    0
}

fn handle(server: &mut Mcp, msg: &Value) -> Option<Value> {
    let id = msg.get("id").cloned()?; // notifications get no reply
    let method = msg["method"].as_str().unwrap_or_default();
    let result = match method {
        "initialize" => {
            let asked = msg["params"]["protocolVersion"].as_str().unwrap_or_default();
            let version = PROTOCOLS.iter().find(|v| **v == asked).copied().unwrap_or(PROTOCOLS[0]);
            Ok(json!({
                "protocolVersion": version,
                "capabilities": { "tools": { "listChanged": false } },
                "serverInfo": { "name": "redline", "title": "Redline", "version": crate::VERSION },
                "instructions": INSTRUCTIONS,
            }))
        }
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({ "tools": tools() })),
        "tools/call" => server.call(&msg["params"]),
        _ => Err((-32601, format!("method not found: {method}"))),
    };
    Some(match result {
        Ok(r) => json!({ "jsonrpc": "2.0", "id": id, "result": r }),
        Err((code, message)) => json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } }),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn server() -> Mcp {
        Mcp { cfg: Config::default(), demo: true, usage: None, scanner: Scanner::default(), history: None }
    }

    #[test]
    fn initialize_negotiates_version() {
        let mut s = server();
        let r =
            handle(&mut s, &json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": { "protocolVersion": "2025-06-18" } }))
                .unwrap();
        assert_eq!(r["result"]["protocolVersion"], "2025-06-18");
        assert_eq!(r["result"]["serverInfo"]["name"], "redline");
        let r =
            handle(&mut s, &json!({ "jsonrpc": "2.0", "id": 2, "method": "initialize", "params": { "protocolVersion": "1999-01-01" } }))
                .unwrap();
        assert_eq!(r["result"]["protocolVersion"], PROTOCOLS[0]);
    }

    #[test]
    fn notifications_get_no_reply() {
        assert!(handle(&mut server(), &json!({ "jsonrpc": "2.0", "method": "notifications/initialized" })).is_none());
    }

    #[test]
    fn lists_and_calls_tools() {
        let mut s = server();
        let r = handle(&mut s, &json!({ "jsonrpc": "2.0", "id": 3, "method": "tools/list" })).unwrap();
        assert_eq!(r["result"]["tools"].as_array().unwrap().len(), 2);

        let r = handle(&mut s, &json!({ "jsonrpc": "2.0", "id": 4, "method": "tools/call", "params": { "name": "get_usage_limits", "arguments": { "provider": "claude" } } })).unwrap();
        let text = r["result"]["content"][0]["text"].as_str().unwrap();
        assert!(text.contains("Claude"), "{text}");
        assert!(!text.contains("lovelace"), "no e-mails in tool output");
        assert_eq!(r["result"]["structuredContent"]["providers"].as_array().unwrap().len(), 1);

        let r = handle(&mut s, &json!({ "jsonrpc": "2.0", "id": 5, "method": "tools/call", "params": { "name": "get_usage_history", "arguments": { "days": 3 } } })).unwrap();
        assert!(r["result"]["structuredContent"]["tokens"].as_u64().unwrap() > 0);

        let r = handle(&mut s, &json!({ "jsonrpc": "2.0", "id": 6, "method": "tools/call", "params": { "name": "nope" } })).unwrap();
        assert!(r["error"].is_object());
    }
}
