# How Redline works

Redline is a single Rust binary: an [egui](https://github.com/emilk/egui)
immediate-mode UI on top of a few plain background threads. There is no async
runtime, no web view and no server.

```
src/
├── main.rs            CLI flags, window setup
├── app.rs             App state, scheduling, workers, sidebar, shortcuts, mini mode
├── model.rs           ProviderId, Snapshot, Limit, Status, Tokens
├── config.rs          Settings (JSON in the OS config folder, atomic writes)
├── providers/         One adapter per tool → Snapshot
│   ├── claude.rs      OAuth usage endpoint + profile
│   ├── codex.rs       `codex app-server` JSON-RPC (+ offline fallback from logs)
│   ├── antigravity.rs `agy usage --json`
│   ├── cli.rs         Find CLIs, run them with timeouts, open sign-in terminals
│   └── http.rs        Shared HTTP agent (native TLS, OS certificate store)
├── history/           Local log scanner → daily aggregates
│   ├── claude_logs.rs ~/.claude/projects/**/*.jsonl
│   └── codex_logs.rs  ~/.codex/sessions/**/*.jsonl
├── pricing.rs         Claude API prices (for the "API value" estimate)
├── notify.rs          Threshold alerts → native notifications
├── theme.rs           15 palettes, fonts, egui style
├── demo.rs            Deterministic fake data for --demo and screenshots
└── ui/                Pages (overview, provider, history, settings, mini) + widgets
```

## Live limits

Each provider is fetched on its own short-lived thread, so a slow CLI never
blocks the UI or the other providers. Results come back to the UI over an
`mpsc` channel as a `Snapshot`, a provider-neutral description of the limits:

```rust
pub struct Snapshot {
    pub provider: ProviderId,
    pub status: Status,          // Ok, SignedOut, NotInstalled, Error, …
    pub account: Option<Account>,
    pub limits: Vec<Limit>,      // used %, reset time, window length
    pub notes: Vec<(String, String)>,
    pub breakdown: Vec<(String, f32)>,
    // …
}
```

Scheduling is in `RedlineApp::logic`:

- Every provider refreshes every `refresh_secs` (2 minutes by default, minimum 30 s).
- After you click **Sign in**, that provider polls every ~6 seconds for 4 minutes, so the card flips to *Live* as soon as you finish in the terminal.
- If a refresh fails but an earlier one succeeded, the last good numbers stay on screen and the error is shown quietly. Flaky Wi-Fi never blanks the dashboard.

### Claude

Claude Code stores an OAuth token in `~/.claude/.credentials.json` (or the
macOS Keychain item `Claude Code-credentials`). Redline reads it at request
time and calls the same endpoint Claude Code's `/usage` command uses:

```
GET https://api.anthropic.com/api/oauth/usage
Authorization: Bearer <token>
anthropic-beta: oauth-2025-04-20
```

If the token has expired, Redline runs `claude auth status`, which lets the CLI
refresh it, and reads the file again. Redline never writes credentials.

### Codex

Redline starts `codex app-server`, the Codex CLI's official JSON-RPC
interface over stdio, and asks for `account/read` and
`account/rateLimits/read`. The CLI handles token refresh. On Windows Redline
launches the native `codex.exe` from the npm package directly, because going
through the `codex.cmd` shim can leave orphaned processes.

If the CLI is unreachable, Redline falls back to the most recent rate-limit
event in the Codex session logs and marks the card *offline*.

### Antigravity

Google's terms don't allow third-party apps to use Antigravity credentials, so
Redline only runs the documented `agy usage --json` command and reads its
quota groups (Gemini; Claude & GPT) with their session and weekly buckets.

## Sign-in

Clicking **Sign in** opens a real terminal window running the vendor's own command
(`claude auth login`, `codex login`, `agy login`). You see exactly what runs
and finish the browser flow the way you normally would. Redline never handles
passwords or tokens during sign-in.

| OS | Terminal used |
|---|---|
| Windows | `cmd /K` in a new console window |
| macOS | Terminal.app via `osascript` |
| Linux | `x-terminal-emulator`, GNOME Terminal, Konsole, kitty or xterm |

## History

The scanner (`history/mod.rs`) runs on its own thread at startup, every 3
minutes and on demand (**Rescan**):

1. List log files and their size and modified time.
2. Re-parse only files that changed since the last scan, in parallel with [rayon](https://github.com/rayon-rs/rayon).
3. Skip lines that can't contain usage before running the JSON parser. A `memchr` substring check makes multi-gigabyte log folders cheap.
4. Deduplicate. Claude logs repeat the same message as it streams, so entries are keyed by message id + request id, keeping the most complete copy. Codex entries are keyed by response id.
5. Aggregate into per-day, per-provider and per-model totals with an API-value estimate from `pricing.rs`.

Everything stays in memory. Nothing is uploaded or cached on disk.

## Rendering

egui redraws only when something changes: input, a background result, or a
once-a-second tick for countdowns. The gauges are custom-painted
(`ui/widgets.rs`) from arcs, ticks and a soft glow, so they stay crisp at any
DPI and in every theme.

## Themes

A `Palette` (`theme.rs`) is 15 colours plus `dark` and `style` (`Rich` or
`Minimal`). The 25 built-ins are `const` data. Custom themes are JSON files in
`<config dir>/themes`: `load_custom()` reads them at start-up and on **Reload**,
starts each one from its `base` palette and overrides the listed colours.
`by_id()` looks up built-ins first, then custom themes. Widgets read
`palette.minimal()` to decide between the glowing tachometer and the flat gauge.
The file format is documented for users in [THEMES.md](THEMES.md).

## Local API

`api.rs` is a deliberately small HTTP/1.1 server on `std::net::TcpListener`
(no framework, no async). It runs on its own thread only while
**Settings → Integrations → Local API** is on, and binds `127.0.0.1` only.

- The UI thread publishes a copy of the current snapshots, history, theme and
  thresholds into a shared `RwLock` whenever something changes (`sync_api` in
  `app.rs`). Requests read that copy; they never block the UI or call vendors.
- Requests whose `Host` header isn't a loopback name are refused (DNS-rebinding
  protection). There are no CORS headers, so other websites can't read it.
- `POST /v1/refresh` sends a signal back to the UI thread through a channel,
  at most once per 15 seconds.
- Key images, badges and the OBS overlay are generated as SVG/HTML from the
  active palette, so they always match the app.

The endpoints are documented in [API.md](API.md) and [openapi.yaml](openapi.yaml).

## Headless modes

`headless.rs` serves two entry points that never open a window:

- `redline --json` fetches every enabled provider in parallel, prints the same
  JSON as `/v1/usage`, and exits.
- `redline mcp` is a Model Context Protocol server: newline-delimited JSON-RPC
  2.0 on stdin/stdout, with logs on stderr. It exposes `get_usage_limits`
  (cached for 30 s) and `get_usage_history` (60 s). See [MCP.md](MCP.md).

On Windows the release binary is a GUI-subsystem app. For `--json` it attaches
to the parent console only when stdout isn't already redirected, so pipes and
files work as expected.

## Stream Deck plugin

`integrations/streamdeck/` holds a dependency-free Node.js plugin. Stream Deck
starts `bin/plugin.js`, which registers over Stream Deck's local WebSocket,
tracks visible keys, and every 10 seconds sets each key's image to
`/v1/key/{provider}.svg` from the local API. It reads Redline's `config.json`
to find the port.
