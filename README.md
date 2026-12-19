<div align="center">

<img src="assets/icon-256.png" width="112" alt="Redline icon">

# Redline

**Every AI coding limit. One native dashboard.**

Claude Code, OpenAI Codex and Google Antigravity on one rev counter,<br>
so you see the red line *before* you hit it.

[![CI](https://github.com/ThomasConway01/redline/actions/workflows/ci.yml/badge.svg)](https://github.com/ThomasConway01/redline/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/ThomasConway01/redline?color=ff3b47&label=release)](https://github.com/ThomasConway01/redline/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/ThomasConway01/redline/total?color=ff3b47)](https://github.com/ThomasConway01/redline/releases)
[![Discord](https://img.shields.io/badge/chat-Discord-5865F2?logo=discord&logoColor=white)](https://discord.gg/R6eGdTGpnB)
[![License: MIT](https://img.shields.io/badge/license-MIT-black)](LICENSE)
![Platforms](https://img.shields.io/badge/platforms-Windows%20%7C%20macOS%20%7C%20Linux-black)
![Rust](https://img.shields.io/badge/built%20with-Rust-orange?logo=rust)

[**⬇ Download for Windows**](https://github.com/ThomasConway01/redline/releases/latest/download/Redline-windows-x64.zip) ·
[macOS](https://github.com/ThomasConway01/redline/releases/latest/download/Redline-macos-universal.dmg) ·
[Linux](https://github.com/ThomasConway01/redline/releases/latest/download/Redline-linux-x64.tar.gz) ·
[All releases](https://github.com/ThomasConway01/redline/releases) ·
[**Discord**](https://discord.gg/R6eGdTGpnB)

<img src="docs/images/hero.png" alt="Redline overview: rev-counter gauges for Claude, Codex and Antigravity" width="100%">

</div>

## Why

You're deep in a refactor, the agent is flying, and then: *rate limited, resets in 3 h 41 m.*

Every AI coding tool has a different limit, a different reset clock and a different hidden settings page.
Redline puts them all on one screen and taps you on the shoulder at 80%.

- **One glance.** Session, weekly and model-specific limits for every tool, with live reset countdowns.
- **Native and tiny.** A single ~9 MB Rust binary. No Electron, no browser, about 65 MB of RAM.
- **Zero secrets stored.** Redline signs in through each vendor's own CLI and never sees your password.
- **Nothing phones home.** No telemetry, no account, no server. Requests go only to the vendors you already use.
- **Plays well with others.** A local API, an MCP server for AI agents, an OBS overlay and a Stream Deck plugin.

---

## Get started in 60 seconds

Redline reads your limits through the official command-line tools (CLIs) of each AI service.
**If you already use Claude Code, Codex or Antigravity in a terminal, you're ready.** If not, Redline will help you install and sign in.

### Windows

1. **Download** [**Redline-windows-x64.zip**](https://github.com/ThomasConway01/redline/releases/latest/download/Redline-windows-x64.zip)
   (on a Snapdragon / ARM laptop, get the [ARM64 build](https://github.com/ThomasConway01/redline/releases/latest/download/Redline-windows-arm64.zip) instead).
2. **Unzip it** (right-click → *Extract All…*) into any folder, for example `C:\Tools\Redline`.
3. **Double-click `Redline.exe`.** No installer and no admin rights needed.
4. **Windows SmartScreen** may say *"Windows protected your PC"* because the app isn't code-signed yet.
   Click **More info → Run anyway**. This only happens the first time.

> Want it in the Start menu? Right-click `Redline.exe` → **Pin to Start**.

### macOS (Apple Silicon and Intel)

1. **Download** [**Redline-macos-universal.dmg**](https://github.com/ThomasConway01/redline/releases/latest/download/Redline-macos-universal.dmg).
2. **Open the .dmg** and drag **Redline** into **Applications**.
3. **The first time only:** right-click Redline in Applications and choose **Open**, then **Open** again.
   (The app isn't notarized by Apple yet.) If macOS still refuses, run this once in Terminal:
   ```sh
   xattr -dr com.apple.quarantine /Applications/Redline.app
   ```

### Linux (x64)

```sh
curl -L https://github.com/ThomasConway01/redline/releases/latest/download/Redline-linux-x64.tar.gz | tar xz
./redline
```

Move `redline` into `~/.local/bin` to run it from anywhere.

### Download not there yet? Build it in one command

macOS and Linux downloads are built automatically by GitHub Actions, so a brand-new release can take a while to get them.
With [Rust](https://rustup.rs) installed, this works on any OS:

```sh
cargo install --git https://github.com/ThomasConway01/redline
redline
```

[docs/BUILDING.md](docs/BUILDING.md) covers the details, including a proper `Redline.app` for macOS.

### What you'll see the first time

Each tool gets a card. Its status tells you what to do:

| The card says | What it means | What to do |
|---|---|---|
| **Live** (with gauges) | You're signed in and it works. | Nothing! Numbers refresh every 2 minutes. |
| **Signed out** | The CLI is installed, but you're not signed in. | Click **Sign in to …**. A terminal opens with the vendor's own login; finish there and Redline updates by itself. |
| **Session expired** | Your sign-in timed out. | Click **Sign in again**. |
| **Not installed** | The CLI isn't on this computer. | Click **Install …** for the official instructions, or switch the tool off in **Settings → Providers** if you don't use it. |
| **Checking…** | Redline is asking the CLI. | Wait a few seconds. The first Codex check can take ~10 s. |

**Just want to look around first?** Start it with simulated data: `Redline.exe --demo` (Windows) or `./redline --demo`.

Stuck? See [Troubleshooting](#troubleshooting) or ask in **[Discord](https://discord.gg/R6eGdTGpnB)**.

---

## Features

| | |
|---|---|
| 🏎️ **Rev-counter gauges** | Every limit as a gauge with a real red zone. Amber at 80%, red at 95%; you choose the thresholds. |
| 🔐 **Sign in to all three** | One click opens the official `claude`, `codex` or `agy` sign-in. Switch accounts or sign out the same way. |
| 🔔 **Desktop alerts** | A native notification when a limit crosses your warning or redline threshold. Once per window, never spammy. |
| 📈 **Usage history** | Tokens per day, per model and per tool, from the logs your CLIs already keep on disk. 53-week heatmap and streaks included. |
| 💸 **API-value estimate** | What your Claude usage would have cost at API prices. Handy for checking your subscription is paying off. |
| 🎨 **25 themes + your own** | Rich or minimal, dark or light. Make your own with a small JSON file, no coding needed. [Guide →](docs/THEMES.md) |
| 🪟 **Mini mode** | An always-on-top HUD with three rings. Park it in a corner and forget it. |
| 🔌 **Local API** | Your usage as JSON, text or images on `127.0.0.1` for Stream Deck, OBS, status bars and scripts. [Docs →](docs/API.md) |
| 🤖 **MCP server** | AI agents can check their own limits before a long task: `redline mcp`. [Setup →](docs/MCP.md) |
| 🕶️ **Privacy mode** | Masks e-mails and org names, so screenshots are safe to share. |
| ⌨️ **Keyboard first** | `Ctrl+R` refresh · `Ctrl+M` mini · `Ctrl+T` next theme · `Ctrl+1…6` pages (`⌘` on macOS) |

<table>
  <tr>
    <td width="50%"><img src="docs/images/provider.png" alt="Provider page with one gauge per limit"></td>
    <td width="50%"><img src="docs/images/history.png" alt="History page with charts, models and heatmap"></td>
  </tr>
  <tr>
    <td align="center"><sub>Every limit, plan and account detail per tool</sub></td>
    <td align="center"><sub>Local history: tokens, models, API value, heatmap</sub></td>
  </tr>
</table>

<p align="center">
  <img src="docs/images/mini.png" alt="Mini mode: three usage rings in a tiny always-on-top window" width="420"><br>
  <sub>Mini mode (<code>Ctrl+M</code>)</sub>
</p>

---

## Themes: make it yours

<img src="docs/images/themes.gif" alt="Redline cycling through Redline, Minimal, Nord, Catppuccin Latte, Dracula, Synthwave and more themes" width="100%">

**25 built-in themes** in two styles: **Rich** (glowing tachometers with a red zone) and **Minimal** (flat, quiet, thin lines).
Pick one in **Settings → Theme**, or press `Ctrl+T` to flip through them.

### Make your own theme in 2 minutes

1. In **Settings → Theme**, select the theme closest to what you want.
2. Click **Export current**. Redline saves it as a JSON file and opens the folder.
3. Open the file in any text editor and change the colours (any `#RRGGBB` value) and the `name`.
4. Click **Reload** in Redline. Your theme appears in the gallery. Click it.

A theme can be as small as one line of changes:

```json
{
  "name": "Redline, but purple",
  "base": "redline",
  "colors": { "accent": "#A78BFA" }
}
```

The **[theme guide](docs/THEMES.md)** explains every colour with a picture, the rich and minimal styles, tips for good contrast,
and how to share your theme. Ready-made examples are in [`examples/themes`](examples/themes).

<img src="docs/images/themes.png" alt="Twelve of the 25 built-in themes" width="100%">

---

## Integrations

<img src="docs/images/integrations.png" alt="Stream Deck keys, an OBS overlay and terminal commands fed by Redline" width="100%">

Turn on **Settings → Integrations → Local API** and Redline serves your usage at `http://127.0.0.1:8276`, on this computer only,
read-only, and with no e-mails or tokens in any response.

| Use it with | How |
|---|---|
| **Stream Deck** | Install the [Redline plugin](integrations/streamdeck) (beta): live gauges on your keys, press to refresh. |
| **OBS / Streamlabs** | Add a Browser Source: `http://127.0.0.1:8276/v1/overlay` (420 × 160, transparent). |
| **Status bars** (waybar, tmux, Starship, PowerShell prompt, Rainmeter) | `curl -s http://127.0.0.1:8276/v1/text` → `Claude 68% · Codex 34% · Antigravity 91%` |
| **Scripts & dashboards** (Python, Node, Home Assistant) | `GET /v1/usage` for full JSON, `GET /v1/history` for token history. |
| **AI agents** (Claude Code, Codex, Cursor, VS Code) | `claude mcp add redline -- redline mcp`. Agents call `get_usage_limits` before long tasks. |
| **One-off / cron** | `redline --json` prints everything and exits; no window needed. |

Copy-paste recipes for each are in the **[API docs](docs/API.md#recipes)** and the **[MCP guide](docs/MCP.md)**.
There's also an [OpenAPI spec](docs/openapi.yaml) if you want to generate a client.

---

## Supported tools

| Tool | What you see | Where the numbers come from | Sign in with |
|---|---|---|---|
| **Claude** (Claude Code, Pro / Max / Team) | 5-hour session, weekly all-models, weekly Opus & Sonnet, extra usage, weekly breakdown | Anthropic's OAuth usage endpoint, using the token Claude Code already stores | `claude auth login` |
| **Codex** (ChatGPT Go / Plus / Pro / Business) | Primary and secondary windows, credits | `codex app-server`, the official JSON-RPC interface of the Codex CLI | `codex login` |
| **Antigravity** (Google AI Pro / Ultra) | Gemini and Claude & GPT quota groups, session and weekly | `agy usage --json` from the Antigravity CLI | `agy login` |

Local **history** reads `~/.claude/projects/**/*.jsonl` and `~/.codex/sessions/**/*.jsonl`. It runs entirely offline.

> Missing your tool? Cursor, Gemini CLI, Copilot and others are on the [roadmap](#roadmap).
> [Adding a provider](docs/ADDING_A_PROVIDER.md) is about 150 lines of Rust. PRs are very welcome.

---

## Command line

```
redline [OPTIONS]          Open the dashboard
redline --json             Print live usage as JSON and exit (for scripts)
redline mcp                Run as an MCP server on stdio (for AI agents)

  --demo                   Use simulated data (no accounts needed)
  --mini                   Start in mini mode (always-on-top HUD)
  --api                    Serve the local API for this run
  --theme <id>             Start with a theme (see --list-themes)
  --page <name>            overview | claude | codex | antigravity | history | settings
  --size <WxH>             Initial window size, e.g. 1280x820
  --screenshot <file>      Render, save a PNG, and exit (great for docs and CI)
  --list-themes            Print every theme id (built-in and your own)
  -V, --version            Print version
```

**Where your settings live:** `config.json` (and your `themes/` folder) in `%APPDATA%\Redline` on Windows,
`~/Library/Application Support/Redline` on macOS and `~/.config/Redline` on Linux.
**Settings → About → Open config folder** takes you there. Set `REDLINE_CONFIG_DIR` to use another folder (e.g. a portable install on a USB stick).

---

## How it works

```
┌──────────────┐  OAuth token you already have   ┌──────────────────────────┐
│  claude CLI  │ ──────────────────────────────▶ │ api.anthropic.com/usage  │
├──────────────┤  JSON-RPC over stdio            ├──────────────────────────┤
│  codex CLI   │ ◀─────────── app-server ──────▶ │ (CLI talks to OpenAI)    │
├──────────────┤  agy usage --json               ├──────────────────────────┤
│  agy CLI     │ ◀─────────────────────────────▶ │ (CLI talks to Google)    │
└──────────────┘                                 └──────────────────────────┘
        │ local JSONL logs
        ▼
   History scanner (rayon, parallel, cached) ──▶  egui UI ──▶ local API · MCP · Stream Deck · OBS
```

- **Credentials stay where they are.** Redline reads the Claude Code token at request time and never writes it anywhere. Codex and Antigravity are queried through their own CLIs, so Redline never touches those tokens at all.
- **Sign-in is the vendor's own flow**, run in a visible terminal window you control.
- **Background threads** fetch each provider on its own schedule (every 2 minutes by default, faster right after a sign-in). A slow tool never freezes the UI.
- **History parsing** is incremental and deduplicated. Only changed files are re-read, so gigabytes of logs rescan in milliseconds.

The full tour is in [docs/HOW_IT_WORKS.md](docs/HOW_IT_WORKS.md).

---

## Troubleshooting

<details>
<summary><b>A card says "Not installed" but the CLI is installed</b></summary>

Redline looks on your `PATH` and in the usual npm, pnpm, Bun, Homebrew, Scoop and `~/.local/bin` folders. If your CLI lives somewhere else,
open **Settings → Providers** and paste the full path into **Custom path**
(find it with `where claude` on Windows or `which claude` on macOS/Linux).
</details>

<details>
<summary><b>A card says "Signed out" but I'm signed in</b></summary>

Your sign-in may have expired. Click **Sign in to …** (or run `claude`, `codex login` or `agy login` yourself) and Redline picks it up within a few seconds.
If you use several accounts, make sure the CLI is signed in to the one you expect: **Switch account** does exactly that.
</details>

<details>
<summary><b>Codex says "Checking…" for a long time</b></summary>

The first check starts `codex app-server`, which can take 10–20 seconds on a cold start. If it never finishes, update the Codex CLI
(`npm i -g @openai/codex`) and press `Ctrl+R`.
</details>

<details>
<summary><b>The History page is empty</b></summary>

History comes from local logs, so it only shows usage of **Claude Code** and **Codex** on *this* computer. Antigravity doesn't keep readable logs.
The first scan of a large log folder can take a few seconds; the page fills in when it's done.
</details>

<details>
<summary><b>Windows says "Windows protected your PC" / macOS says the app "can't be opened"</b></summary>

The builds aren't code-signed yet (that costs money we haven't spent). On Windows click **More info → Run anyway**.
On macOS right-click the app → **Open**, or run `xattr -dr com.apple.quarantine /Applications/Redline.app`.
You can always [build it yourself](docs/BUILDING.md) from this source.
</details>

<details>
<summary><b>Local API: "Port 8276 is already in use"</b></summary>

Another program is using that port. Pick a different one in **Settings → Integrations → Port** (anything from 1024 to 65535).
The Stream Deck plugin follows the new port automatically.
</details>

<details>
<summary><b>Nothing here helps</b></summary>

Ask in **[Discord](https://discord.gg/R6eGdTGpnB)** (fastest) or [open an issue](https://github.com/ThomasConway01/redline/issues/new/choose).
Include your OS, Redline version (**Settings → About**) and what the card says. Turn on **Privacy mode** before sharing screenshots.
</details>

---

## FAQ

<details>
<summary><b>Is it safe? Will it get my account flagged?</b></summary>

Redline only does what the official tools do. It calls the same usage endpoint Claude Code uses for `/usage`, and asks the Codex and Antigravity CLIs for the numbers they already show you. It polls gently (every 2 minutes by default) and never sends prompts or uses your quota.
</details>

<details>
<summary><b>Does Redline store my password or tokens?</b></summary>

No. It has no login of its own. Tokens stay in the vendor CLIs' own storage. Redline's config file holds only your preferences.
</details>

<details>
<summary><b>Why go through the CLIs instead of logging in directly?</b></summary>

Three reasons: you only sign in once, Redline never handles credentials, and it respects each vendor's terms. Google, for example, does not allow third-party apps to use Antigravity credentials directly, but `agy usage` is a supported, documented command.
</details>

<details>
<summary><b>Is "API value" what I'm paying?</b></summary>

No. It estimates what your Claude Code tokens would cost at public API prices, including cache reads and writes. Subscriptions are flat-rate; this shows how much value you get from yours.
</details>

<details>
<summary><b>Is the local API a security risk?</b></summary>

It's off by default. When on, it listens only on `127.0.0.1` (never your network), is read-only, never returns tokens, e-mails or organisation names,
and rejects requests addressed to any other host name to block DNS-rebinding tricks. Details in [docs/API.md](docs/API.md#privacy-and-security).
</details>

<details>
<summary><b>Why Rust and egui?</b></summary>

A dashboard you leave open all day should cost almost nothing. Redline starts in under a second, idles at about 0% CPU, and ships as one small executable with no runtime to install.
</details>

---

## Roadmap

- [x] Custom themes from JSON files
- [x] Local API, OBS overlay and Stream Deck plugin
- [x] MCP server for AI agents
- [ ] System tray / menu-bar icon with the headline percentage
- [ ] More tools: Cursor, Gemini CLI, GitHub Copilot, Windsurf, Amp, OpenRouter
- [ ] Usage forecast ("at this pace you hit the weekly limit Thursday 14:00")
- [ ] Signed and notarized builds, plus winget / Homebrew / AUR packages
- [ ] Auto-update

Have an idea? Share it in [Discord](https://discord.gg/R6eGdTGpnB) or [open a feature request](https://github.com/ThomasConway01/redline/issues/new/choose).

---

## Community and support

- 💬 **[Discord](https://discord.gg/R6eGdTGpnB)**: help, theme sharing, show-and-tell, early builds. The quickest way to get an answer.
- 🗣️ **[GitHub Discussions](https://github.com/ThomasConway01/redline/discussions)**: ideas and longer conversations.
- 🐛 **[Issues](https://github.com/ThomasConway01/redline/issues/new/choose)**: bugs and feature requests.
- 🔒 **Security problem?** Please report it privately: see [SECURITY.md](SECURITY.md).

## Contributing

Redline is deliberately easy to hack on: one crate, no async runtime and no build-time codegen.
The [contributing guide](CONTRIBUTING.md) takes about five minutes to read. Good first issues:
[a new theme](docs/THEMES.md#share-your-theme), [a new provider](docs/ADDING_A_PROVIDER.md), or a new chart on the History page.

```sh
git clone https://github.com/ThomasConway01/redline && cd redline
cargo run -- --demo
```

**Working with an AI coding agent?** The repo is set up for it: [AGENTS.md](AGENTS.md) (also read by Claude Code via [CLAUDE.md](CLAUDE.md),
and by Copilot via [.github/copilot-instructions.md](.github/copilot-instructions.md)) has the code map, commands and rules,
and [llms.txt](llms.txt) summarises the project for LLMs.

If Redline saved you from a mid-refactor rate limit, **a ⭐ helps other people find it.**

[![Star History Chart](https://api.star-history.com/svg?repos=ThomasConway01/redline&type=Date)](https://star-history.com/#ThomasConway01/redline&Date)

## License

[MIT](LICENSE). The bundled Inter font is under the [SIL Open Font License](assets/fonts/OFL-Inter.txt).

<sub>Redline is an independent project and is not affiliated with, endorsed by or sponsored by Anthropic, OpenAI or Google.
Claude, Codex and Antigravity are trademarks of their respective owners.</sub>
