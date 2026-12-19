# Adding a provider

Redline is built so that a new AI tool is one small module plus a few one-line
match arms. This guide walks through it with a made-up tool called **Acme**.

> **Ground rule:** use an *official* data source: a documented API, a
> supported CLI command or the tool's own local logs. Never scrape a web app
> and never ask the user for a password. If the vendor's terms forbid
> third-party access, go through their CLI the way the Antigravity provider does.

## 1. Find the data

Figure out where the tool exposes usage, from best to worst:

1. **A CLI command with JSON output**, like `agy usage --json`. This is the most stable option, and the CLI handles auth.
2. **A CLI RPC mode**, like `codex app-server`.
3. **A documented HTTP endpoint**, using a token the vendor's CLI already stores on disk, like Claude's `~/.claude/.credentials.json`.

Capture one real response, delete anything personal from it, and keep it as a test fixture.

## 2. Register the id (`src/model.rs`)

```rust
pub const PROVIDERS: usize = 4; // was 3

pub enum ProviderId { Claude, Codex, Antigravity, Acme }

pub const ALL: [ProviderId; PROVIDERS] = [/* …, */ ProviderId::Acme];
```

Then add `Acme` arms to `name()`, `vendor()` and `index()` (the next index is `3`).
Every per-provider array in the app is `[T; PROVIDERS]`, so they grow automatically.

## 3. Write the adapter (`src/providers/acme.rs`)

An adapter is one blocking function. It runs on a background thread, so
blocking I/O is fine. Keep **parsing** separate from **fetching** so it can be tested:

```rust
use serde_json::Value;

use super::cli;
use crate::config::ProviderSettings;
use crate::model::{Account, Limit, ProviderId, Snapshot, Status};

pub const SIGN_IN: &[&str] = &["login"];
pub const SIGN_OUT: &[&str] = &["logout"];

pub fn fetch(settings: &ProviderSettings) -> Snapshot {
    let Some(exe) = cli::find("acme", &settings.cli_path) else {
        return Snapshot::new(ProviderId::Acme, Status::NotInstalled);
    };
    let mut cmd = cli::command(&exe);
    cmd.args(["usage", "--json"]);
    let out = match cli::run(cmd, std::time::Duration::from_secs(30)) {
        Ok(o) => o,
        Err(e) => return Snapshot::error(ProviderId::Acme, e),
    };
    if out.stdout.contains("not logged in") {
        return Snapshot::new(ProviderId::Acme, Status::SignedOut);
    }
    match serde_json::from_str::<Value>(&out.stdout) {
        Ok(v) => parse_usage(&v),
        Err(_) => Snapshot::error(ProviderId::Acme, "Unexpected output from acme usage"),
    }
}

/// Pure function: JSON in, snapshot out. Unit-test this.
pub fn parse_usage(v: &Value) -> Snapshot {
    let mut snap = Snapshot::new(ProviderId::Acme, Status::Ok);
    snap.source = "acme usage --json".into();
    snap.account = Some(Account { plan: v["plan"].as_str().map(Into::into), ..Default::default() });
    snap.limits.push(Limit {
        id: "acme.monthly".into(),
        label: "Monthly".into(),
        group: None,
        used_pct: v["used_fraction"].as_f64().unwrap_or(0.0) as f32 * 100.0,
        resets_at: v["resets_at"].as_str().and_then(|s| s.parse().ok()),
        window: Some(chrono::Duration::days(30)),
    });
    snap
}

#[cfg(test)]
mod tests {
    #[test]
    fn parses_fixture() {
        let v = serde_json::json!({ "plan": "pro", "used_fraction": 0.25 });
        let s = super::parse_usage(&v);
        assert_eq!(s.limits[0].used_pct, 25.0);
    }
}
```

What the `Status` values mean:

| Status | When | What the UI does |
|---|---|---|
| `Ok` | Numbers fetched | Shows gauges |
| `NotInstalled` | CLI not found | "Install" button linking to `install_url` |
| `SignedOut` / `Expired` | No or expired login | "Sign in" button that runs `SIGN_IN` in a terminal |
| `Error(msg)` | Anything else | Keeps the last good numbers and shows `msg` |

The first limit in `snap.limits` with the highest `used_pct` becomes the
headline number on the overview card, in the sidebar and in mini mode.

## 4. Wire it up (`src/providers/mod.rs`)

```rust
pub mod acme;

// in meta():
ProviderId::Acme => Meta {
    cli: "acme",
    sign_in: acme::SIGN_IN,
    sign_out: acme::SIGN_OUT,
    install_url: "https://acme.dev/docs/cli",
    install_hint: "npm install -g @acme/cli",
    web_usage_url: "https://acme.dev/settings/usage",
},

// in fetch():
ProviderId::Acme => acme::fetch(settings),
```

## 5. Settings and colours

- **`src/config.rs`**: add `pub acme: ProviderSettings` and arms in `provider()` and `provider_mut()`. Thanks to `#[serde(default)]`, old config files keep working.
- **`src/theme.rs`**: add an `acme: Color32` field to `Palette`, give it a colour in every theme, and add an arm to `Palette::provider()`. Pick a hue that differs from the other providers in both light and dark themes.
- **`src/demo.rs`**: add a believable demo snapshot so `--demo` and the README screenshots include the new tool. Use a fake identity.
- **`src/providers/cli.rs`** (optional): if the CLI installs somewhere unusual, add that folder to `extra_dirs()`. GUI apps on macOS don't inherit your shell PATH.

## 6. Local history (optional)

If the tool writes per-request token logs, add `src/history/acme_logs.rs` with a
`parse(path) -> Vec<Entry>` function, then list its files in `Scanner::scan` in
`src/history/mod.rs`. See `codex_logs.rs` for a compact example. Entries are
deduplicated by `key`, so make it stable, for example a hash of the response id.

## 7. Check your work

```sh
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test
cargo run -- --demo        # does the card look right?
cargo run                  # does it work against your real account?
```

Then open a PR with a demo screenshot. Thank you! 🏁
