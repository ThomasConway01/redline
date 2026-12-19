<div align="center">

<img src="assets/icon-256.png" width="112" alt="Redline icon">

# Redline

**Every AI coding limit. One native dashboard.**

Claude Code, OpenAI Codex and Google Antigravity on one rev counter,<br>
so you see the red line *before* you hit it.

[![CI](https://github.com/ThomasConway01/redline/actions/workflows/ci.yml/badge.svg)](https://github.com/ThomasConway01/redline/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/ThomasConway01/redline?color=ff3b47&label=release)](https://github.com/ThomasConway01/redline/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/ThomasConway01/redline/total?color=ff3b47)](https://github.com/ThomasConway01/redline/releases)
[![License: MIT](https://img.shields.io/badge/license-MIT-black)](LICENSE)
![Platforms](https://img.shields.io/badge/platforms-Windows%20%7C%20macOS%20%7C%20Linux-black)
![Rust](https://img.shields.io/badge/built%20with-Rust-orange?logo=rust)

[**Download for Windows**](https://github.com/ThomasConway01/redline/releases/latest/download/Redline-windows-x64.zip) ·
[macOS](https://github.com/ThomasConway01/redline/releases/latest/download/Redline-macos-universal.dmg) ·
[Linux](https://github.com/ThomasConway01/redline/releases/latest/download/Redline-linux-x64.tar.gz) ·
[All releases](https://github.com/ThomasConway01/redline/releases)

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

## Features

| | |
|---|---|
| 🏎️ **Rev-counter gauges** | Every limit as a gauge with a real red zone. Amber at 80%, red at 95%; you choose the thresholds. |
| 🔐 **Sign in to all three** | One click opens the official `claude`, `codex` or `agy` sign-in. Switch accounts or sign out the same way. |
| 🔔 **Desktop alerts** | A native notification when a limit crosses your warning or redline threshold. Once per window, never spammy. |
| 📈 **Usage history** | Tokens per day, per model and per tool, parsed from the logs your CLIs already keep on disk. 53-week heatmap and streaks included. |
| 💸 **API-value estimate** | What your Claude usage would have cost at API prices. Handy for checking your subscription is paying off. |
| 🎨 **15 themes** | Redline, Midnight, Graphite, Daylight, Paper, Nord, Dracula, Catppuccin Mocha & Latte, Tokyo Night, Gruvbox, Rosé Pine, Solarized Light, Synthwave and Phosphor. |
| 🪟 **Mini mode** | An always-on-top HUD with three rings. Park it in a corner and forget it. |
| 🕶️ **Privacy mode** | Masks emails and org names, so screenshots are safe to share. |
| ⌨️ **Keyboard first** | `Ctrl+R` refresh · `Ctrl+M` mini · `Ctrl+T` next theme · `Ctrl+1…6` pages |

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

### Themes

<img src="docs/images/themes.png" alt="Eight of the fifteen built-in themes" width="100%">

## Supported tools

| Tool | What you see | Where the numbers come from | Sign in with |
|---|---|---|---|
| **Claude** (Claude Code, Pro / Max / Team) | 5-hour session, weekly all-models, weekly Opus & Sonnet, extra usage, weekly breakdown | Anthropic's OAuth usage endpoint, using the token Claude Code already stores | `claude auth login` |
| **Codex** (ChatGPT Go / Plus / Pro / Business) | Primary and secondary windows, credits | `codex app-server`, the official JSON-RPC interface of the Codex CLI | `codex login` |
| **Antigravity** (Google AI Pro / Ultra) | Gemini and Claude & GPT quota groups, session and weekly | `agy usage --json` from the Antigravity CLI | `agy login` |

Local **history** reads `~/.claude/projects/**/*.jsonl` and `~/.codex/sessions/**/*.jsonl`. It runs entirely offline.

> Missing your tool? Cursor, Gemini CLI, Copilot and others are on the [roadmap](#roadmap).
> [Adding a provider](docs/ADDING_A_PROVIDER.md) is about 150 lines of Rust. PRs are very welcome.

## Install

### Windows

1. Download **[Redline-windows-x64.zip](https://github.com/ThomasConway01/redline/releases/latest/download/Redline-windows-x64.zip)**, or the [ARM64 build](https://github.com/ThomasConway01/redline/releases/latest/download/Redline-windows-arm64.zip).
2. Unzip and run `Redline.exe`. No installer, no admin rights.
3. SmartScreen may warn about an unrecognised app because builds are not code-signed yet. Click **More info → Run anyway**.

### macOS

1. Download **[Redline-macos-universal.dmg](https://github.com/ThomasConway01/redline/releases/latest/download/Redline-macos-universal.dmg)**. It runs natively on both Apple Silicon and Intel.
2. Drag **Redline** to Applications.
3. The app is not notarized yet. The first time, right-click it and choose **Open**, or run:
   ```sh
   xattr -dr com.apple.quarantine /Applications/Redline.app
   ```

### Linux

```sh
curl -L https://github.com/ThomasConway01/redline/releases/latest/download/Redline-linux-x64.tar.gz | tar xz
./redline
```

### From source (any OS)

```sh
cargo install --git https://github.com/ThomasConway01/redline
```

See **[docs/BUILDING.md](docs/BUILDING.md)** for prerequisites, cross-compiling and packaging a macOS `.app`.

## First run

Redline looks for the `claude`, `codex` and `agy` CLIs on your PATH, plus the usual npm and Homebrew folders.

- **Already signed in?** Your numbers appear within a few seconds.
- **Not signed in?** Click **Sign in** on a card. Finish in the terminal window that opens, and Redline picks it up automatically.
- **CLI not installed?** The card links to the official install guide.
- **Just looking?** Run `redline --demo` to explore with simulated data.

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
   History scanner (rayon, parallel, cached) ──▶  egui UI (immediate mode, GPU)
```

- **Credentials stay where they are.** Redline reads the Claude Code token at request time and never writes it anywhere. Codex and Antigravity are queried through their own CLIs, so Redline never touches those tokens at all.
- **Sign-in is the vendor's own flow**, run in a visible terminal window you control.
- **Background threads** fetch each provider on its own schedule (every 2 minutes by default, faster right after a sign-in). A slow tool never freezes the UI.
- **History parsing** is incremental and deduplicated. Only changed files are re-read, so gigabytes of logs rescan in milliseconds.

The full tour is in [docs/HOW_IT_WORKS.md](docs/HOW_IT_WORKS.md).

## Command line

```
redline [OPTIONS]

  --demo                 Use simulated data (no accounts needed)
  --mini                 Start in mini mode (always-on-top HUD)
  --theme <id>           Start with a theme (see --list-themes)
  --page <name>          overview | claude | codex | antigravity | history | settings
  --size <WxH>           Initial window size, e.g. 1280x820
  --screenshot <file>    Render, save a PNG, and exit (great for docs and CI)
  --list-themes          Print the built-in theme ids
  -V, --version          Print version
```

Settings live in `config.json` inside `%APPDATA%\Redline` (Windows), `~/Library/Application Support/Redline` (macOS) or `~/.config/Redline` (Linux).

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
<summary><b>Why is Antigravity's history empty?</b></summary>

The Antigravity CLI does not keep local token logs that Redline can read, so only its live limits are shown.
</details>

<details>
<summary><b>Why Rust and egui?</b></summary>

A dashboard you leave open all day should cost almost nothing. Redline starts in under a second, idles at about 0% CPU, and ships as one small executable with no runtime to install.
</details>

## Roadmap

- [ ] System tray / menu-bar icon with the headline percentage
- [ ] More tools: Cursor, Gemini CLI, GitHub Copilot, Windsurf, Amp, OpenRouter
- [ ] Usage forecast ("at this pace you hit the weekly limit Thursday 14:00")
- [ ] Signed and notarized builds, plus winget / Homebrew / AUR packages
- [ ] Custom themes from a TOML file
- [ ] Auto-update

Have an idea? [Open a feature request](https://github.com/ThomasConway01/redline/issues/new/choose).

## Contributing

Redline is deliberately easy to hack on: one crate, no async runtime and no build-time codegen.
The [contributing guide](CONTRIBUTING.md) takes about five minutes to read. Good first issues:
[a new theme](src/theme.rs), [a new provider](docs/ADDING_A_PROVIDER.md), or a new chart on the History page.

```sh
git clone https://github.com/ThomasConway01/redline && cd redline
cargo run -- --demo
```

If Redline saved you from a mid-refactor rate limit, **a ⭐ helps other people find it.**

[![Star History Chart](https://api.star-history.com/svg?repos=ThomasConway01/redline&type=Date)](https://star-history.com/#ThomasConway01/redline&Date)

## License

[MIT](LICENSE). The bundled Inter font is under the [SIL Open Font License](assets/fonts/OFL-Inter.txt).

<sub>Redline is an independent project and is not affiliated with, endorsed by or sponsored by Anthropic, OpenAI or Google.
Claude, Codex and Antigravity are trademarks of their respective owners.</sub>
