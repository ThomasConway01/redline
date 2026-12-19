//! Local HTTP API: your usage as JSON, text and SVG for Stream Deck keys,
//! OBS overlays, status bars and scripts.
//!
//! * Off by default; enable it in Settings → Integrations.
//! * Binds to 127.0.0.1 only and rejects any `Host` that isn't loopback, so
//!   web pages can't reach it through DNS rebinding.
//! * Read-only, except `POST /v1/refresh` (rate-limited).
//! * Never exposes e-mail addresses, organisation names or tokens.
//!
//! Plain `std::net`: requests are tiny and rare, so no async runtime needed.
//! The endpoint reference lives in `docs/API.md`.

use std::io::{Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, RwLock};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use chrono::Utc;
use egui::Color32;
use serde_json::{Value, json};

use crate::format;
use crate::history::Report;
use crate::model::{Limit, PROVIDERS, ProviderId, Snapshot, Status};
use crate::theme::{self, Palette};

pub const DEFAULT_PORT: u16 = 8276;

/// What the API serves. The app writes it whenever something changes.
pub struct Shared {
    pub snaps: Vec<Snapshot>,
    pub enabled: [bool; PROVIDERS],
    pub history: Arc<Report>,
    pub history_ready: bool,
    pub palette: &'static Palette,
    pub warn_at: f32,
    pub critical_at: f32,
    pub demo: bool,
}

impl Default for Shared {
    fn default() -> Self {
        Self {
            snaps: ProviderId::ALL.iter().map(|p| Snapshot::loading(*p)).collect(),
            enabled: [true; PROVIDERS],
            history: Arc::new(Report::default()),
            history_ready: false,
            palette: theme::by_id("redline"),
            warn_at: 80.0,
            critical_at: 95.0,
            demo: false,
        }
    }
}

pub type SharedState = Arc<RwLock<Shared>>;

/// A running server. Dropping it stops the listener thread.
pub struct Server {
    pub port: u16,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Server {
    pub fn start(port: u16, state: SharedState, refresh: Sender<()>, ctx: egui::Context) -> Result<Self, String> {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port)).map_err(|e| match e.kind() {
            std::io::ErrorKind::AddrInUse => format!("Port {port} is already in use"),
            _ => format!("Couldn't open port {port}: {e}"),
        })?;
        listener.set_nonblocking(true).map_err(|e| e.to_string())?;
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let thread = std::thread::Builder::new()
            .name("redline-api".into())
            .spawn(move || {
                let mut last_refresh: Option<Instant> = None;
                while !flag.load(Ordering::Relaxed) {
                    match listener.accept() {
                        Ok((stream, _)) => {
                            let mut try_refresh = || {
                                let wait = last_refresh.map(|t| REFRESH_GAP.saturating_sub(t.elapsed())).unwrap_or_default();
                                if wait.is_zero() {
                                    last_refresh = Some(Instant::now());
                                    let _ = refresh.send(());
                                    ctx.request_repaint();
                                }
                                wait
                            };
                            handle(stream, port, &state, &mut try_refresh);
                        }
                        Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => std::thread::sleep(Duration::from_millis(40)),
                        Err(_) => std::thread::sleep(Duration::from_millis(200)),
                    }
                }
            })
            .map_err(|e| e.to_string())?;
        Ok(Self { port, stop, thread: Some(thread) })
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

// ------------------------------------------------------------------ HTTP

struct Response {
    status: u16,
    content_type: &'static str,
    body: Vec<u8>,
}

impl Response {
    fn json(v: &Value) -> Self {
        Self { status: 200, content_type: "application/json; charset=utf-8", body: serde_json::to_vec_pretty(v).unwrap_or_default() }
    }
    fn text(status: u16, s: impl Into<String>) -> Self {
        Self { status, content_type: "text/plain; charset=utf-8", body: s.into().into_bytes() }
    }
    fn svg(s: String) -> Self {
        Self { status: 200, content_type: "image/svg+xml; charset=utf-8", body: s.into_bytes() }
    }
    fn html(s: String) -> Self {
        Self { status: 200, content_type: "text/html; charset=utf-8", body: s.into_bytes() }
    }
    fn error(status: u16, msg: &str) -> Self {
        let mut r = Self::json(&json!({ "error": msg }));
        r.status = status;
        r
    }
}

/// Minimum time between refreshes triggered through the API.
const REFRESH_GAP: Duration = Duration::from_secs(15);

/// `try_refresh` starts a refresh if allowed and returns how long to wait otherwise.
fn handle(mut stream: TcpStream, port: u16, state: &SharedState, try_refresh: &mut dyn FnMut() -> Duration) {
    let _ = stream.set_nonblocking(false);
    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(2)));

    let mut buf = Vec::with_capacity(1024);
    let mut chunk = [0u8; 1024];
    while !buf.windows(4).any(|w| w == b"\r\n\r\n") && buf.len() < 16 * 1024 {
        match stream.read(&mut chunk) {
            Ok(0) | Err(_) => break,
            Ok(n) => buf.extend_from_slice(&chunk[..n]),
        }
    }
    let req = String::from_utf8_lossy(&buf);
    let mut lines = req.lines();
    let mut first = lines.next().unwrap_or_default().split_whitespace();
    let (method, target) = (first.next().unwrap_or_default(), first.next().unwrap_or("/"));
    let host = lines.take_while(|l| !l.is_empty()).find_map(|l| {
        let (k, v) = l.split_once(':')?;
        k.trim().eq_ignore_ascii_case("host").then(|| v.trim().to_string())
    });

    let resp = if !host.as_deref().is_none_or(is_loopback_host) {
        Response::error(403, "Redline's API only answers requests addressed to localhost")
    } else {
        match method {
            "GET" | "HEAD" => route(target, port, state),
            "POST" if path_of(target) == "/v1/refresh" => {
                let wait = try_refresh();
                if wait.is_zero() {
                    let mut r = Response::json(&json!({ "ok": true, "message": "Refresh started" }));
                    r.status = 202;
                    r
                } else {
                    let secs = wait.as_secs() + 1;
                    let mut r = Response::json(
                        &json!({ "ok": false, "message": format!("Refreshed moments ago. Try again in {secs}s."), "retry_after_secs": secs }),
                    );
                    r.status = 429;
                    r
                }
            }
            "OPTIONS" => Response::text(204, ""),
            _ => Response::error(405, "Use GET (or POST /v1/refresh)"),
        }
    };

    let reason = match resp.status {
        200 => "OK",
        202 => "Accepted",
        204 => "No Content",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        429 => "Too Many Requests",
        _ => "Error",
    };
    let head = format!(
        "HTTP/1.1 {} {reason}\r\nContent-Type: {}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n",
        resp.status,
        resp.content_type,
        resp.body.len()
    );
    let _ = stream.write_all(head.as_bytes());
    if method != "HEAD" {
        let _ = stream.write_all(&resp.body);
    }
    let _ = stream.flush();
}

fn is_loopback_host(h: &str) -> bool {
    let name = if h.starts_with('[') { h.split(']').next().map(|s| &s[1..]).unwrap_or(h) } else { h.split(':').next().unwrap_or(h) };
    matches!(name.to_ascii_lowercase().as_str(), "127.0.0.1" | "localhost" | "::1")
}

fn path_of(target: &str) -> &str {
    target.split('?').next().unwrap_or("/").trim_end_matches('/')
}

fn query<'a>(target: &'a str, key: &str) -> Option<&'a str> {
    target.split_once('?')?.1.split('&').find_map(|kv| {
        let (k, v) = kv.split_once('=').unwrap_or((kv, ""));
        (k == key).then_some(v)
    })
}

fn route(target: &str, port: u16, state: &SharedState) -> Response {
    let Ok(s) = state.read() else { return Response::error(500, "state unavailable") };
    let path = path_of(target);
    let palette = query(target, "theme").map(theme::by_id).unwrap_or(s.palette);
    let segs: Vec<&str> = path.split('/').filter(|x| !x.is_empty()).collect();
    match segs.as_slice() {
        [] | ["v1"] => Response::json(&index(port)),
        ["v1", "health"] => Response::json(&json!({ "ok": true, "version": crate::VERSION })),
        ["v1", "usage"] => Response::json(&usage_json(&s)),
        ["v1", "usage", id] => match pick(&s, id) {
            Some(snap) => Response::json(&provider_json(snap, s.enabled[snap.provider.index()], s.warn_at, s.critical_at)),
            None => Response::error(404, "Unknown provider. Use claude, codex, antigravity or top."),
        },
        ["v1", "history"] => {
            let days = query(target, "days").and_then(|d| d.parse().ok()).unwrap_or(30u32).clamp(1, 400);
            Response::json(&history_json(&s, days))
        }
        ["v1", "text"] => Response::text(200, text_all(&s)),
        ["v1", "text", id] => match pick(&s, id) {
            Some(snap) => Response::text(200, text_one(snap)),
            None => Response::text(404, "unknown provider"),
        },
        ["v1", "key", file] => match file.strip_suffix(".svg").and_then(|id| pick(&s, id)) {
            Some(snap) => {
                let size = query(target, "size").and_then(|v| v.parse().ok()).unwrap_or(144u32).clamp(36, 512);
                let limit = query(target, "limit");
                Response::svg(key_svg(snap, limit, palette, s.warn_at, s.critical_at, size))
            }
            None => Response::error(404, "Use /v1/key/{claude|codex|antigravity|top}.svg"),
        },
        ["v1", "badge", file] => match file.strip_suffix(".svg").and_then(|id| pick(&s, id)) {
            Some(snap) => Response::svg(badge_svg(snap, palette, s.warn_at, s.critical_at)),
            None => Response::error(404, "Use /v1/badge/{claude|codex|antigravity|top}.svg"),
        },
        ["v1", "overlay"] => Response::html(overlay_html(palette)),
        _ => Response::error(404, "Not found. GET / lists every endpoint."),
    }
}

fn index(port: u16) -> Value {
    let base = format!("http://127.0.0.1:{port}");
    json!({
        "app": "redline",
        "version": crate::VERSION,
        "docs": format!("{}/blob/main/docs/API.md", crate::REPO_URL),
        "endpoints": {
            "usage": format!("{base}/v1/usage"),
            "usage_one": format!("{base}/v1/usage/{{claude|codex|antigravity|top}}"),
            "history": format!("{base}/v1/history?days=30"),
            "text": format!("{base}/v1/text"),
            "stream_deck_key": format!("{base}/v1/key/claude.svg?size=144"),
            "badge": format!("{base}/v1/badge/claude.svg"),
            "obs_overlay": format!("{base}/v1/overlay"),
            "refresh": format!("POST {base}/v1/refresh"),
        }
    })
}

// ------------------------------------------------------------------ data

pub fn provider_slug(p: ProviderId) -> String {
    p.name().to_ascii_lowercase()
}

fn parse_provider(s: &str) -> Option<ProviderId> {
    ProviderId::ALL.into_iter().find(|p| p.name().eq_ignore_ascii_case(s))
}

/// A provider by name, or `top`: the enabled provider closest to a limit.
fn pick<'a>(s: &'a Shared, id: &str) -> Option<&'a Snapshot> {
    if matches!(id, "top" | "hottest") {
        return s
            .snaps
            .iter()
            .filter(|x| s.enabled[x.provider.index()] && x.status.is_ok())
            .max_by(|a, b| headline_pct(a).total_cmp(&headline_pct(b)))
            .or_else(|| s.snaps.first());
    }
    let p = parse_provider(id)?;
    s.snaps.iter().find(|x| x.provider == p)
}

fn headline_pct(s: &Snapshot) -> f32 {
    s.headline().map(|l| l.used_pct).unwrap_or(0.0)
}

pub fn status_str(s: &Status) -> &'static str {
    match s {
        Status::Loading => "loading",
        Status::Ok => "ok",
        Status::NotInstalled => "not_installed",
        Status::SignedOut => "signed_out",
        Status::Expired => "expired",
        Status::Error(_) => "error",
    }
}

fn level(pct: f32, warn: f32, crit: f32) -> &'static str {
    if pct >= crit {
        "critical"
    } else if pct >= warn {
        "warn"
    } else {
        "ok"
    }
}

fn round1(x: f32) -> f64 {
    (x as f64 * 10.0).round() / 10.0
}

fn limit_json(l: &Limit, warn: f32, crit: f32) -> Value {
    let now = Utc::now();
    json!({
        "id": l.id,
        "label": l.full_label(),
        "group": l.group,
        "used_pct": round1(l.used_pct),
        "remaining_pct": round1(l.remaining_pct()),
        "level": level(l.used_pct, warn, crit),
        "resets_at": l.resets_at.map(|t| t.to_rfc3339()),
        "resets_in_secs": l.resets_at.map(|t| (t - now).num_seconds().max(0)),
        "window_mins": l.window.map(|w| w.num_minutes()),
    })
}

pub fn provider_json(s: &Snapshot, enabled: bool, warn: f32, crit: f32) -> Value {
    json!({
        "id": provider_slug(s.provider),
        "name": s.provider.name(),
        "vendor": s.provider.vendor(),
        "enabled": enabled,
        "status": status_str(&s.status),
        "error": match &s.status { Status::Error(e) => Some(e.as_str()), _ => None },
        "plan": s.account.plan,
        "headline": s.headline().map(|l| limit_json(l, warn, crit)),
        "limits": s.limits.iter().map(|l| limit_json(l, warn, crit)).collect::<Vec<_>>(),
        "source": s.source,
        "offline": s.offline,
        "fetched_at": s.fetched_at.to_rfc3339(),
    })
}

pub fn usage_json(s: &Shared) -> Value {
    json!({
        "app": "redline",
        "version": crate::VERSION,
        "demo": s.demo,
        "generated_at": Utc::now().to_rfc3339(),
        "thresholds": { "warn": s.warn_at, "critical": s.critical_at },
        "providers": s.snaps.iter().map(|x| provider_json(x, s.enabled[x.provider.index()], s.warn_at, s.critical_at)).collect::<Vec<_>>(),
    })
}

fn history_json(s: &Shared, days: u32) -> Value {
    if !s.history_ready {
        return json!({ "ready": false });
    }
    let h = &s.history;
    let range = h.summary(Some(days), None);
    let today = h.summary(Some(1), None);
    let per_provider = |toks: &[crate::model::Tokens; PROVIDERS]| {
        ProviderId::ALL.iter().map(|p| (provider_slug(*p), json!(toks[p.index()].total()))).collect::<serde_json::Map<_, _>>()
    };
    let series: Vec<Value> = h
        .series(days, None)
        .into_iter()
        .map(|(date, toks, cost)| {
            let by: serde_json::Map<String, Value> = ProviderId::ALL.iter().map(|p| (provider_slug(*p), json!(toks[p.index()]))).collect();
            json!({ "date": date.to_string(), "tokens": toks.iter().sum::<u64>(), "by_provider": by, "api_value_usd": (cost * 100.0).round() / 100.0 })
        })
        .collect();
    json!({
        "ready": true,
        "days": days,
        "tokens": range.total_tokens(),
        "tokens_by_provider": per_provider(&range.tokens),
        "requests": range.total_requests(),
        "api_value_usd": (range.total_cost() * 100.0).round() / 100.0,
        "active_days": range.active_days,
        "streak_days": h.streak(),
        "today": { "tokens": today.total_tokens(), "requests": today.total_requests(), "api_value_usd": (today.total_cost() * 100.0).round() / 100.0 },
        "models": range.models.iter().take(15).map(|(p, m, a)| json!({
            "provider": provider_slug(*p), "model": m, "tokens": a.tokens.total(), "requests": a.requests, "api_value_usd": (a.cost * 100.0).round() / 100.0,
        })).collect::<Vec<_>>(),
        "series": series,
    })
}

fn text_one(s: &Snapshot) -> String {
    match (&s.status, s.headline()) {
        (Status::Ok, Some(l)) => format::pct(l.used_pct),
        (Status::Ok, None) => "–".into(),
        (st, _) => status_str(st).replace('_', " "),
    }
}

fn text_all(s: &Shared) -> String {
    s.snaps
        .iter()
        .filter(|x| s.enabled[x.provider.index()])
        .map(|x| format!("{} {}", x.provider.name(), text_one(x)))
        .collect::<Vec<_>>()
        .join(" · ")
}

// ------------------------------------------------------------------ SVG

fn css(c: Color32) -> String {
    theme::to_hex(c)
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// SVG arc from `from` degrees, sweeping `sweep` degrees clockwise.
fn arc_path(cx: f32, cy: f32, r: f32, from: f32, sweep: f32) -> String {
    let sweep = sweep.clamp(0.01, 359.99);
    let (a0, a1) = (from.to_radians(), (from + sweep).to_radians());
    let (x0, y0) = (cx + r * a0.cos(), cy + r * a0.sin());
    let (x1, y1) = (cx + r * a1.cos(), cy + r * a1.sin());
    let large = if sweep > 180.0 { 1 } else { 0 };
    format!("M {x0:.2} {y0:.2} A {r:.2} {r:.2} 0 {large} 1 {x1:.2} {y1:.2}")
}

/// A square key image: tachometer arc, percentage, reset countdown, name.
pub fn key_svg(s: &Snapshot, limit: Option<&str>, t: &Palette, warn: f32, crit: f32, size: u32) -> String {
    let l = match limit {
        Some(id) => s.limits.iter().find(|l| l.id == id || l.id.ends_with(&format!(".{id}"))).or(s.headline()),
        None => s.headline(),
    };
    let ok = s.status.is_ok();
    let base = t.provider(s.provider);
    let (pct_text, sub, color, sweep) = match (ok, l) {
        (true, Some(l)) => {
            let col = t.level(l.used_pct, base, warn, crit);
            let sub = l.resets_at.map(format::until).unwrap_or_else(|| l.label.clone());
            (format!("{:.0}%", l.used_pct.clamp(0.0, 100.0)), sub, col, 270.0 * (l.used_pct / 100.0).clamp(0.0, 1.0))
        }
        _ => {
            let msg = match s.status {
                Status::SignedOut | Status::Expired => "sign in",
                Status::NotInstalled => "not installed",
                Status::Loading => "loading",
                _ => "offline",
            };
            ("–".into(), msg.to_string(), base, 0.0)
        }
    };
    let width = if t.minimal() { 7.0 } else { 11.0 };
    let track = arc_path(72.0, 66.0, 46.0, 135.0, 270.0);
    let value = if sweep > 0.5 {
        format!(
            r#"<path d="{}" fill="none" stroke="{}" stroke-width="{width}" stroke-linecap="round"/>"#,
            arc_path(72.0, 66.0, 46.0, 135.0, sweep),
            css(color)
        )
    } else {
        String::new()
    };
    let font = "Inter, 'Segoe UI', 'SF Pro Display', Helvetica, Arial, sans-serif";
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{size}" height="{size}" viewBox="0 0 144 144"><rect width="144" height="144" fill="{bg}"/><path d="{track}" fill="none" stroke="{trk}" stroke-width="{width}" stroke-linecap="round"/>{value}<text x="72" y="74" text-anchor="middle" font-family="{font}" font-size="28" font-weight="800" letter-spacing="-0.5" fill="{fg}">{pct}</text><text x="72" y="95" text-anchor="middle" font-family="{font}" font-size="13" font-weight="600" fill="{dim}">{sub}</text><text x="72" y="133" text-anchor="middle" font-family="{font}" font-size="16" font-weight="700" fill="{name_col}">{name}</text></svg>"#,
        bg = css(t.bg),
        trk = css(t.surface2),
        fg = css(t.text),
        dim = css(t.text_dim),
        name_col = css(base),
        pct = esc(&pct_text),
        sub = esc(&sub),
        name = esc(s.provider.name()),
    )
}

/// A shields.io-style badge: `Claude | 68%`.
pub fn badge_svg(s: &Snapshot, t: &Palette, warn: f32, crit: f32) -> String {
    let label = s.provider.name();
    let value = text_one(s);
    let color = match (s.status.is_ok(), s.headline()) {
        (true, Some(l)) => t.level(l.used_pct, t.ok, warn, crit),
        _ => t.text_faint,
    };
    let lw = 12.0 + label.len() as f32 * 7.0;
    let vw = 12.0 + value.chars().count() as f32 * 7.5;
    let w = lw + vw;
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{w:.0}" height="20" role="img" aria-label="{label}: {value}"><clipPath id="r"><rect width="{w:.0}" height="20" rx="4"/></clipPath><g clip-path="url(#r)"><rect width="{lw:.0}" height="20" fill="#2B2B33"/><rect x="{lw:.0}" width="{vw:.0}" height="20" fill="{c}"/></g><g fill="#fff" text-anchor="middle" font-family="Verdana, DejaVu Sans, sans-serif" font-size="11"><text x="{lx:.1}" y="14">{label}</text><text x="{vx:.1}" y="14">{value}</text></g></svg>"##,
        c = css(color),
        lx = lw / 2.0,
        vx = lw + vw / 2.0,
        label = esc(label),
        value = esc(&value),
    )
}

/// A transparent overlay page for OBS / streaming software (Browser Source).
fn overlay_html(t: &Palette) -> String {
    format!(
        r#"<!doctype html>
<html><head><meta charset="utf-8"><title>Redline overlay</title>
<!-- OBS: add a Browser Source with this URL, width 420, height 160. ?providers=claude,codex shows only those. ?bg=1 adds a backdrop. -->
<style>
  :root {{ --fg: {fg}; --dim: {dim}; --track: {track}; --warn: {warn}; --danger: {danger}; --claude: {claude}; --codex: {codex}; --antigravity: {antigravity}; }}
  html, body {{ margin: 0; background: transparent; font-family: Inter, 'Segoe UI', Helvetica, Arial, sans-serif; }}
  #row {{ display: flex; gap: 18px; padding: 12px; }}
  .p {{ display: flex; flex-direction: column; align-items: center; color: var(--fg); text-shadow: 0 1px 3px rgba(0,0,0,.6); }}
  .ring {{ position: relative; width: 84px; height: 84px; display: grid; place-items: center; }}
  .ring::before {{ content: ""; position: absolute; inset: 0; border-radius: 50%;
           background: conic-gradient(var(--c) calc(var(--v) * 1%), var(--track) 0);
           -webkit-mask: radial-gradient(farthest-side, transparent calc(100% - 9px), #000 calc(100% - 8px));
           mask: radial-gradient(farthest-side, transparent calc(100% - 9px), #000 calc(100% - 8px)); }}
  .ring b {{ position: relative; font-size: 21px; font-weight: 800; }}
  .n {{ margin-top: 6px; font-weight: 700; font-size: 14px; }}
  .s {{ font-size: 11px; color: var(--dim); }}
</style></head>
<body><div id="row"></div>
<script>
const params = new URLSearchParams(location.search);
const only = (params.get("providers") || "").split(",").filter(Boolean);
if (params.get("bg")) document.body.style.background = "{bg}";
function fmt(secs) {{ if (secs == null) return ""; const h = Math.floor(secs / 3600), m = Math.floor(secs % 3600 / 60); return h >= 24 ? Math.floor(h / 24) + "d " + (h % 24) + "h" : h ? h + "h " + m + "m" : m + "m"; }}
async function tick() {{
  try {{
    const data = await (await fetch("/v1/usage", {{ cache: "no-store" }})).json();
    const row = document.getElementById("row");
    row.innerHTML = "";
    for (const p of data.providers) {{
      if (!p.enabled || (only.length && !only.includes(p.id))) continue;
      const h = p.headline, v = h ? h.used_pct : 0;
      const c = !h ? "var(--track)" : h.level === "critical" ? "var(--danger)" : h.level === "warn" ? "var(--warn)" : `var(--${{p.id}})`;
      const el = document.createElement("div");
      el.className = "p";
      el.innerHTML = `<div class="ring" style="--v:${{v}};--c:${{c}}"><b>${{h ? Math.round(v) + "%" : "–"}}</b></div><div class="n">${{p.name}}</div><div class="s">${{h ? (h.label + (h.resets_in_secs != null ? " · " + fmt(h.resets_in_secs) : "")) : p.status.replace("_", " ")}}</div>`;
      row.appendChild(el);
    }}
  }} catch (e) {{ /* Redline closed: keep the last frame */ }}
}}
tick(); setInterval(tick, 5000);
</script></body></html>"#,
        fg = css(t.text),
        dim = css(t.text_dim),
        bg = css(t.bg),
        track = css(t.surface2),
        warn = css(t.warn),
        danger = css(t.danger),
        claude = css(t.claude),
        codex = css(t.codex),
        antigravity = css(t.antigravity),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loopback_hosts() {
        for ok in ["127.0.0.1:8276", "localhost:8276", "LOCALHOST", "[::1]:8276", "127.0.0.1"] {
            assert!(is_loopback_host(ok), "{ok}");
        }
        for bad in ["evil.example:8276", "127.0.0.1.evil.example", "192.168.1.5:8276", "[::2]:8276"] {
            assert!(!is_loopback_host(bad), "{bad}");
        }
    }

    #[test]
    fn query_parsing() {
        assert_eq!(query("/v1/key/claude.svg?size=72&theme=nord", "theme"), Some("nord"));
        assert_eq!(query("/v1/key/claude.svg?size=72", "theme"), None);
        assert_eq!(path_of("/v1/usage/?x=1"), "/v1/usage");
    }

    #[test]
    fn json_has_no_personal_data() {
        let mut shared = Shared { snaps: crate::demo::snapshots().to_vec(), demo: true, ..Default::default() };
        shared.snaps[0].account.email = Some("ada@example.com".into());
        shared.snaps[0].account.organization = Some("Analytical Engines".into());
        let out = usage_json(&shared).to_string();
        assert!(!out.contains("ada@example.com"));
        assert!(!out.contains("Analytical Engines"));
        assert!(out.contains("\"used_pct\""));
    }

    #[test]
    fn key_svg_renders() {
        let snaps = crate::demo::snapshots();
        let svg = key_svg(&snaps[0], None, theme::by_id("redline"), 80.0, 95.0, 144);
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
        assert!(svg.contains("68%"));
        let top = Shared { snaps: snaps.to_vec(), ..Default::default() };
        assert_eq!(pick(&top, "top").map(|s| s.provider), Some(ProviderId::Antigravity));
    }
}
