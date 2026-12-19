# Local API

Redline can serve your live usage to other apps on your computer: Stream Deck keys, OBS overlays,
status bars, shell prompts, home-automation dashboards, scripts and AI agents.

<img src="images/integrations.png" alt="Stream Deck keys, an OBS overlay and a terminal, all fed by Redline's local API" width="100%">

- [Turn it on](#turn-it-on)
- [Quick examples](#quick-examples)
- [Endpoints](#endpoints)
- [Response format](#response-format)
- [Recipes](#recipes): Stream Deck, OBS, waybar, tmux, PowerShell prompt, Home Assistant, Rainmeter, Python, Node
- [Privacy and security](#privacy-and-security)
- [Without the app running: `--json`](#without-the-app-running---json)
- [For AI agents: MCP](#for-ai-agents-mcp)

Machine-readable spec: [`openapi.yaml`](openapi.yaml) (OpenAPI 3.1).

---

## Turn it on

**Settings → Integrations → Local API**. That's it: Redline now answers at **`http://127.0.0.1:8276`**.

- Change the port in the same card if something else already uses 8276.
- Or start Redline with `redline --api` to enable it for one run without changing your settings.
- The API lives inside the app, so **Redline must be running** (minimised or in mini mode is fine).
  Need the numbers without the window? Use [`redline --json`](#without-the-app-running---json).

Check it works by opening <http://127.0.0.1:8276/v1/usage> in your browser.

---

## Quick examples

```sh
# One line for a status bar
curl -s http://127.0.0.1:8276/v1/text
# Claude 68% · Codex 34% · Antigravity 91%

# Just one tool
curl -s http://127.0.0.1:8276/v1/text/claude
# 68%

# Full details as JSON (jq is optional)
curl -s http://127.0.0.1:8276/v1/usage | jq '.providers[] | {id, used: .headline.used_pct, resets_in: .headline.resets_in_secs}'

# Ask Redline to re-read every tool now
curl -s -X POST http://127.0.0.1:8276/v1/refresh
```

PowerShell:

```powershell
(Invoke-RestMethod http://127.0.0.1:8276/v1/usage).providers | Select-Object id, @{n='used';e={$_.headline.used_pct}}
```

---

## Endpoints

All endpoints are `GET` unless noted. `{id}` is `claude`, `codex`, `antigravity`, or **`top`**: whichever enabled tool is closest to a limit right now.

| Endpoint | Returns | Use it for |
|---|---|---|
| `/` | JSON list of endpoints | Discovery |
| `/v1/health` | `{"ok": true, "version": "0.2.0"}` | "Is Redline running?" checks |
| `/v1/usage` | Every tool: status, plan, all limits | Dashboards, scripts |
| `/v1/usage/{id}` | One tool | Widgets for a single tool |
| `/v1/history?days=30` | Token totals, cost estimate, per-day series, top models, streak (`days` 1–400, default 30) | Charts, weekly reports |
| `/v1/text` | `Claude 68% · Codex 34% · Antigravity 91%` (plain text) | Status bars, prompts, tmux |
| `/v1/text/{id}` | `68%` (or `signed out`, `not installed`…) | Same, for one tool |
| `/v1/key/{id}.svg` | A square gauge image | Stream Deck, Loupedeck, Touch Portal, e-ink displays |
| `/v1/badge/{id}.svg` | A small shields-style badge | READMEs on your machine, Notion, local pages |
| `/v1/overlay` | A transparent HTML page with live rings | OBS / Streamlabs Browser Source |
| `POST /v1/refresh` | `202` (started) or `429` with `retry_after_secs` | A "refresh" button. Limited to once every 15 seconds. |

### Image options

`/v1/key/{id}.svg` and `/v1/badge/{id}.svg` accept:

| Query | Example | Meaning |
|---|---|---|
| `theme` | `?theme=nord` | Any built-in or [custom theme](THEMES.md) id. Default: the theme you use in the app. |
| `size` | `?size=72` | Key only. Pixel size, 36–512, default 144. |
| `limit` | `?limit=weekly` | Key only. Show a specific limit instead of the busiest one: a full id (`antigravity.gemini-weekly`) or the part after the last dot (`weekly`, `opus`). |

`/v1/overlay` accepts `?providers=claude,codex` (only those), `?theme=…` and `?bg=1` (adds a solid background for previews).

### Status codes

| Code | Meaning |
|---|---|
| `200` | OK |
| `202` | Refresh started |
| `403` | The request's `Host` header wasn't `127.0.0.1`, `localhost` or `[::1]` (see [security](#privacy-and-security)) |
| `404` | Unknown path or tool id. The JSON body says what's valid. |
| `405` | Wrong method (everything is `GET`, except `POST /v1/refresh`) |
| `429` | Refreshed less than 15 s ago. Body has `retry_after_secs`. |

---

## Response format

### `GET /v1/usage`

```jsonc
{
  "app": "redline",
  "version": "0.2.0",
  "demo": false,                       // true when Redline runs with --demo
  "generated_at": "2026-12-19T21:59:15Z",
  "thresholds": { "warn": 80.0, "critical": 95.0 },   // from Settings
  "providers": [ /* one object per tool, as below */ ]
}
```

### A provider (`GET /v1/usage/claude`)

```jsonc
{
  "id": "claude",
  "name": "Claude",
  "vendor": "Anthropic",
  "enabled": true,                     // switched on in Settings → Providers
  "status": "ok",                      // ok | loading | signed_out | expired | not_installed | error
  "error": null,                       // a message when status is "error"
  "plan": "Max 20x",                   // null if unknown
  "headline": { /* the busiest limit, same shape as below; null if none */ },
  "limits": [
    {
      "id": "claude.session",          // stable id, safe to match on
      "label": "Session",              // human label, e.g. "Weekly · Opus"
      "group": null,                   // e.g. "Gemini" for Antigravity quota groups
      "used_pct": 68.0,
      "remaining_pct": 32.0,
      "level": "ok",                   // ok | warn | critical, using your thresholds
      "resets_at": "2026-12-19T23:41:15Z",   // null if the tool doesn't say
      "resets_in_secs": 6116,
      "window_mins": 300               // 300 = 5 hours, 10080 = 1 week; null if unknown
    }
  ],
  "source": "Claude OAuth usage API",  // where the numbers came from
  "offline": false,                    // true = last known values, the latest fetch failed
  "fetched_at": "2026-12-19T21:59:15Z"
}
```

Limit ids you'll see today:

| Tool | Limit ids |
|---|---|
| Claude | `claude.session`, `claude.weekly`, and model-specific weekly limits such as `claude.weekly.opus` and `claude.weekly.sonnet` (only the ones your plan has) |
| Codex | `codex.codex.primary`, `codex.codex.secondary` (labels say "Session", "Weekly" or "Monthly" depending on your plan), plus `codex.<name>.primary` for model-specific limits |
| Antigravity | `antigravity.gemini-5h`, `antigravity.gemini-weekly`, `antigravity.3p-5h`, `antigravity.3p-weekly` (`3p` = the "Claude & GPT" group) |

New limits appear when the vendors add them, so match on the ids you need and ignore the rest.

### `GET /v1/history?days=7`

```jsonc
{
  "ready": true,                       // false (and nothing else) while the first log scan runs
  "days": 7,
  "tokens": 221950006,
  "tokens_by_provider": { "claude": 160000000, "codex": 61950006, "antigravity": 0 },
  "requests": 4120,
  "api_value_usd": 312.45,             // Claude usage priced at public API rates
  "active_days": 7,
  "streak_days": 34,
  "today": { "tokens": 15310807, "requests": 277, "api_value_usd": 10.18 },
  "models": [ { "provider": "claude", "model": "claude-opus-5-5", "tokens": 19134361, "requests": 320, "api_value_usd": 21.2 } ],
  "series": [ { "date": "2026-12-19", "tokens": 15310807, "by_provider": { "claude": 11759352, "codex": 3551455, "antigravity": 0 }, "api_value_usd": 10.18 } ]
}
```

History comes from the logs Claude Code and Codex keep on your disk. Antigravity doesn't keep readable logs, so it's always `0` here.

---

## Recipes

### Stream Deck

Install the ready-made plugin: see [`integrations/streamdeck`](../integrations/streamdeck). Four actions (Claude, Codex, Antigravity, "closest to a limit"); press a key to refresh.

Using a different deck app (Loupedeck, Touch Portal, Bitfocus Companion)? Point any "image from URL" button at
`http://127.0.0.1:8276/v1/key/top.svg?size=144`.

### OBS / Streamlabs overlay

1. Sources → **+** → **Browser**.
2. URL: `http://127.0.0.1:8276/v1/overlay`, width **420**, height **160**.
3. Done. The background is transparent and it updates every 5 seconds.

Only want some tools? `http://127.0.0.1:8276/v1/overlay?providers=claude,codex`.

### waybar (Linux)

```jsonc
"custom/redline": {
  "exec": "curl -sf http://127.0.0.1:8276/v1/text || echo 'Redline off'",
  "interval": 60,
  "format": "⏱ {}"
}
```

### tmux

```tmux
set -g status-right '#(curl -sf http://127.0.0.1:8276/v1/text/top) | %H:%M'
set -g status-interval 60
```

### PowerShell prompt (Windows)

Add to your `$PROFILE`:

```powershell
function prompt {
  $u = try { (Invoke-WebRequest http://127.0.0.1:8276/v1/text/top -UseBasicParsing -TimeoutSec 1).Content } catch { "" }
  "[$u] PS $($PWD.Path)> "
}
```

### Starship

```toml
[custom.redline]
command = "curl -sf http://127.0.0.1:8276/v1/text/claude"
when = "curl -sf http://127.0.0.1:8276/v1/health"
format = "[claude $output]($style) "
style = "bold red"
```

### Home Assistant

```yaml
sensor:
  - platform: rest
    name: Claude usage
    resource: http://127.0.0.1:8276/v1/usage/claude
    value_template: "{{ value_json.headline.used_pct }}"
    unit_of_measurement: "%"
    scan_interval: 120
```

Home Assistant must run on the same computer as Redline, because the API only listens on `127.0.0.1`.

### Rainmeter (Windows desktop widget)

```ini
[MeasureClaude]
Measure=WebParser
URL=http://127.0.0.1:8276/v1/text/claude
RegExp=(?siU)^(.*)$
UpdateRate=60

[MeterClaude]
Meter=String
MeasureName=MeasureClaude
Text=Claude %1
```

### Python

```python
import json, urllib.request

usage = json.load(urllib.request.urlopen("http://127.0.0.1:8276/v1/usage"))
for p in usage["providers"]:
    h = p["headline"]
    if h and h["level"] != "ok":
        print(f'{p["name"]}: {h["label"]} at {h["used_pct"]:.0f}%, resets in {h["resets_in_secs"] // 60} min')
```

### Node.js

```js
const usage = await (await fetch("http://127.0.0.1:8276/v1/usage")).json();
const hot = usage.providers.filter((p) => p.headline?.level === "critical");
if (hot.length) console.log("Slow down:", hot.map((p) => p.name).join(", "));
```

---

## Privacy and security

The API is **off by default**. When it's on:

- **This computer only.** It listens on `127.0.0.1`, never on your network.
- **No secrets, no identity.** Responses never contain tokens, e-mail addresses or organisation names. Only percentages, plans and reset times.
- **Read-only.** The only thing a request can trigger is a refresh, at most once every 15 seconds.
- **Protected against DNS rebinding.** Requests whose `Host` header isn't `127.0.0.1`, `localhost` or `[::1]` get `403`, so a malicious website can't trick your browser into reading it through a look-alike domain.
- **No CORS headers.** Web pages on other sites can't read the API from your browser. Local tools (curl, scripts, OBS, Stream Deck) aren't affected.

---

## Without the app running: `--json`

```sh
redline --json
```

Fetches every enabled tool once, prints the same JSON as `/v1/usage`, and exits. Handy for cron jobs and CI.
It takes a few seconds (it starts each tool's CLI from scratch), so for anything that updates often, use the API instead.

```sh
redline --json | jq -r '.providers[] | "\(.name): \(.headline.used_pct // "–")%"'
```

```powershell
redline --json | ConvertFrom-Json | Select-Object -ExpandProperty providers
```

On Windows, use the full path to `Redline.exe` if its folder isn't on your `PATH`, e.g. `& "C:\Tools\Redline\Redline.exe" --json`.

---

## For AI agents: MCP

Redline is also an [MCP](https://modelcontextprotocol.io) server, so Claude Code, Codex, Cursor, VS Code and other agents can check
their own limits before starting a long task. It doesn't need the app or the API to be running. See **[MCP.md](MCP.md)**.

---

Building something with the API? Show it off in [Discord](https://discord.gg/R6eGdTGpnB). The API is versioned (`/v1/`): fields may be
added in minor releases, but existing fields won't change meaning or disappear without a `/v2/`.
