# AGENTS.md

Instructions for AI coding agents (Claude Code, Codex, Cursor, Copilot, Gemini, Aider…) working **on** this repository.
Humans: [CONTRIBUTING.md](CONTRIBUTING.md) says the same in a friendlier way.

> **Using Redline from an agent** (checking rate limits before a long task) is a different thing:
> see [docs/MCP.md](docs/MCP.md) (`redline mcp`) and [docs/API.md](docs/API.md) (local HTTP API).

## What this is

Redline is a native desktop dashboard (Rust + egui) that shows AI coding subscription limits for
**Claude Code**, **OpenAI Codex** and **Google Antigravity** in one window, plus local token history,
25 themes, a loopback HTTP API, an MCP server and a Stream Deck plugin.
One crate, ~7k lines, no async runtime, no build-time codegen.

## Commands

```sh
cargo run -- --demo                     # run with simulated data: no accounts needed, use this to see UI changes
cargo test                              # unit tests (fast, offline, no accounts)
cargo clippy --all-targets -- -D warnings
cargo fmt                               # rustfmt.toml: max_width 140, edition 2024
cargo run -- --demo --page settings --screenshot shot.png   # render a page to PNG and exit
```

All four of `fmt`, `clippy -D warnings`, `test` and `build` must pass; CI runs them on Windows, macOS and Linux, plus an MSRV (1.95) check.
Linux needs: `sudo apt install libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libxkbcommon-dev libssl-dev pkg-config`.

## Map of the code

| Path | What lives there |
|---|---|
| `src/main.rs` | CLI flags (`HELP` text), window setup, `--json` / `mcp` dispatch |
| `src/app.rs` | `RedlineApp`: state, background fetch threads, shortcuts, screenshot mode, API server lifecycle (`sync_api`) |
| `src/model.rs` | Shared types: `ProviderId`, `Snapshot`, `Limit`, `Status`, `Account`. `PROVIDERS` = number of providers |
| `src/providers/` | One file per vendor. `mod.rs` has `fetch()`, CLI discovery (`locate`) and sign-in/out commands |
| `src/history/` | Parallel, incremental parser for local Claude Code and Codex JSONL logs → `Report` |
| `src/pricing.rs` | Per-model API prices used for the "API value" estimate |
| `src/theme.rs` | `Palette`, `Style` (rich/minimal), the 25 built-in `THEMES`, custom JSON theme loader, fonts |
| `src/ui/` | One file per page (`overview`, `provider`, `history`, `settings`, `mini`) plus `widgets.rs` (gauges, bars, heatmap) |
| `src/api.rs` | Local HTTP API on 127.0.0.1 (std `TcpListener`, no framework): JSON, text, SVG keys/badges, OBS overlay |
| `src/headless.rs` | `redline --json` and `redline mcp` (MCP server over stdio) |
| `src/demo.rs` | Deterministic fake data for `--demo`, tests and screenshots |
| `src/config.rs` | `config.json` in the OS config dir (`REDLINE_CONFIG_DIR` overrides) |
| `src/notify.rs` | Desktop notifications when limits cross thresholds |
| `integrations/streamdeck/` | Stream Deck plugin: `manifest.json` + dependency-free `bin/plugin.js` (Node 24) |
| `examples/themes/` | Example custom themes; a test loads every file |
| `scripts/` | `screenshots.py` (README images), `make_icon.py`, `pack_streamdeck.py`, `bundle-macos.sh` |
| `docs/` | `THEMES.md`, `API.md`, `openapi.yaml`, `MCP.md`, `HOW_IT_WORKS.md`, `ADDING_A_PROVIDER.md`, `BUILDING.md` |

## Rules that matter here

1. **Privacy first.** Never log, print, store or send tokens. Never put real e-mails, names, org names or home paths into
   code, tests, screenshots or docs: use `--demo` data (`ada@lovelace.dev`) and `format::mask_email`. The API and MCP output
   must never include e-mail or organisation (`tests::json_has_no_personal_data` guards this).
2. **No new network destinations.** Redline talks only to the vendors' own endpoints/CLIs and to 127.0.0.1. No telemetry, analytics or update pings.
3. **Credentials stay with the vendor CLIs.** Sign-in runs the vendor's own CLI in a visible terminal. Don't add password fields or OAuth flows of our own.
4. **Keep the UI thread free.** Network, process and disk work goes on a background thread and reports back via the `Msg` channel in `app.rs`.
5. **Keep it light.** Think twice before adding a dependency; no async runtime. Prefer `std`.
6. **Per-provider arrays** are `[T; PROVIDERS]` indexed by `ProviderId::index()`. Adding a provider means updating `PROVIDERS`, `ProviderId::ALL` and every match the compiler points at.
7. **API is versioned** (`/v1/`). Add fields freely; don't rename or remove them. Update `docs/API.md` and `docs/openapi.yaml` together.
8. **Cross-platform.** Code must build on Windows, macOS and Linux. Gate OS-specific code with `#[cfg(...)]`.
9. **Style.** Short doc comments on public items; plain British English in UI text ("colour", "behaviour"); no emoji in the UI.

## Common tasks

- **Add a built-in theme:** copy a `Palette` in `THEMES` (`src/theme.rs`), give it a unique `id`, run `cargo test` (uniqueness test), check with `cargo run -- --demo --theme <id>`, add it to the table in `docs/THEMES.md`.
- **Add a provider:** follow [docs/ADDING_A_PROVIDER.md](docs/ADDING_A_PROVIDER.md). Add demo data in `src/demo.rs` too.
- **Add an API endpoint:** route in `api::route`, test in `api::tests`, document in `docs/API.md` + `docs/openapi.yaml`.
- **Add an MCP tool:** `tools()` and `Mcp::call` in `src/headless.rs`, test in `headless::tests`, document in `docs/MCP.md`.
- **Change the UI:** verify with `cargo run -- --demo --screenshot out.png --page <page>` and look at the PNG; check a light theme (`--theme daylight`) and a minimal one (`--theme minimal`) too.
- **Regenerate README images:** `cargo build --release && python scripts/screenshots.py` (always demo data).

## Definition of done

- `cargo fmt`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass.
- New behaviour has a unit test where practical (parsers, API, MCP, themes are all unit-tested offline).
- User-visible changes are in `CHANGELOG.md` under *Unreleased* and in the relevant doc.
- No personal data anywhere in the diff.
