# Changelog

All notable changes to Redline are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.2.0] - 2026-12-19

Themes you can make your own, and Redline's numbers everywhere else. 🔌

### Added

- **10 new themes** (25 in total), including **Minimal** and **Minimal Light**, GitHub Dark & Light, One Dark, Monokai, Everforest, Kanagawa, Sakura and High Contrast.
- **Minimal style:** flat, thin gauges and tighter cards. Any theme can use it.
- **Custom themes:** drop JSON files into the `themes` folder. **Settings → Theme** gains *Export current*, *Reload* and *Open folder*. See [docs/THEMES.md](docs/THEMES.md) and [examples/themes](examples/themes).
- **Local API** (off by default) on `127.0.0.1:8276`: JSON usage and history, plain text for status bars, SVG key images and badges, an OBS overlay, and `POST /v1/refresh`. See [docs/API.md](docs/API.md) and [docs/openapi.yaml](docs/openapi.yaml).
- **Stream Deck plugin** (beta) with four actions. See [integrations/streamdeck](integrations/streamdeck).
- **MCP server:** `redline mcp` lets AI agents call `get_usage_limits` and `get_usage_history`. See [docs/MCP.md](docs/MCP.md).
- `--json` prints live usage and exits; `--api` serves the API for one run; `REDLINE_CONFIG_DIR` overrides the config folder.
- **Settings → Integrations** card and a Discord link in **About**.
- `AGENTS.md`, `CLAUDE.md`, `llms.txt` and Copilot instructions for AI coding agents.

### Changed

- `Ctrl+T` and `--list-themes` include your own themes.
- README rewritten with a step-by-step quick start and troubleshooting.

## [0.1.0] - 2026-12-19

The first release. 🏁

### Added

- Live usage limits for **Claude** (OAuth usage API), **Codex** (`codex app-server`) and **Antigravity** (`agy usage --json`).
- One-click sign in, switch account and sign out through each vendor's own CLI.
- Rev-counter gauges with configurable warning and redline thresholds.
- Desktop notifications when a limit crosses a threshold.
- Local history from Claude Code and Codex logs: daily tokens, per-model breakdown, API-value estimate, streaks and a 53-week heatmap.
- 15 built-in themes, interface scaling and privacy mode.
- Mini mode: a tiny always-on-top HUD.
- `--demo`, `--theme`, `--page`, `--size` and `--screenshot` command-line flags.
- Release builds for Windows (x64, ARM64), macOS (universal) and Linux.

[Unreleased]: https://github.com/ThomasConway01/redline/compare/v0.2.0...HEAD
[0.2.0]: https://github.com/ThomasConway01/redline/releases/tag/v0.2.0
[0.1.0]: https://github.com/ThomasConway01/redline/releases/tag/v0.1.0
