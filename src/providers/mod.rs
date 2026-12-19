//! Provider adapters. Each one turns a vendor's official data source into a
//! [`Snapshot`]. To add a new tool, see `docs/ADDING_A_PROVIDER.md`.

pub mod antigravity;
pub mod claude;
pub mod cli;
pub mod codex;
mod http;

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use crate::config::ProviderSettings;
use crate::model::{ProviderId, Snapshot};

/// Static facts about a provider: how to install it, sign in, and where its
/// web usage page lives.
pub struct Meta {
    pub cli: &'static str,
    pub sign_in: &'static [&'static str],
    pub sign_out: &'static [&'static str],
    pub install_url: &'static str,
    pub install_hint: &'static str,
    pub web_usage_url: &'static str,
}

pub fn meta(id: ProviderId) -> Meta {
    match id {
        ProviderId::Claude => Meta {
            cli: "claude",
            sign_in: claude::SIGN_IN,
            sign_out: claude::SIGN_OUT,
            install_url: "https://code.claude.com/docs/en/setup",
            install_hint: "Install Claude Code",
            web_usage_url: "https://claude.ai/settings/usage",
        },
        ProviderId::Codex => Meta {
            cli: "codex",
            sign_in: codex::SIGN_IN,
            sign_out: codex::SIGN_OUT,
            install_url: "https://github.com/openai/codex",
            install_hint: "Install the Codex CLI",
            web_usage_url: "https://chatgpt.com/codex/settings/usage",
        },
        ProviderId::Antigravity => Meta {
            cli: "agy",
            sign_in: antigravity::SIGN_IN,
            sign_out: antigravity::SIGN_OUT,
            install_url: "https://antigravity.google/docs/cli",
            install_hint: "Install the Antigravity CLI (agy)",
            web_usage_url: "https://antigravity.google/docs/cli/commands/usage/",
        },
    }
}

/// Fetch a fresh snapshot. Blocking, so call it off the UI thread.
pub fn fetch(id: ProviderId, settings: &ProviderSettings) -> Snapshot {
    let r = std::panic::catch_unwind(|| match id {
        ProviderId::Claude => claude::fetch(settings),
        ProviderId::Codex => codex::fetch(settings),
        ProviderId::Antigravity => antigravity::fetch(settings),
    });
    r.unwrap_or_else(|_| Snapshot::error(id, "Internal error while reading usage"))
}

/// Where Redline found the vendor CLI. Cached for a few seconds because the
/// UI asks every frame and a PATH walk touches dozens of folders.
pub fn locate(id: ProviderId, settings: &ProviderSettings) -> Option<PathBuf> {
    type Cache = Mutex<HashMap<(ProviderId, String), (Instant, Option<PathBuf>)>>;
    static CACHE: OnceLock<Cache> = OnceLock::new();
    let key = (id, settings.cli_path.clone());
    let cache = CACHE.get_or_init(Default::default);
    if let Some((at, hit)) = cache.lock().ok()?.get(&key)
        && at.elapsed() < Duration::from_secs(10)
    {
        return hit.clone();
    }
    let found = cli::find(meta(id).cli, &settings.cli_path);
    if let Ok(mut c) = cache.lock() {
        c.insert(key, (Instant::now(), found.clone()));
    }
    found
}

/// Open the vendor's own sign-in flow in a terminal window.
pub fn sign_in(id: ProviderId, settings: &ProviderSettings) -> Result<(), String> {
    run_in_terminal(id, settings, meta(id).sign_in, "Sign in to")
}

pub fn sign_out(id: ProviderId, settings: &ProviderSettings) -> Result<(), String> {
    run_in_terminal(id, settings, meta(id).sign_out, "Sign out of")
}

fn run_in_terminal(id: ProviderId, settings: &ProviderSettings, args: &[&str], verb: &str) -> Result<(), String> {
    let m = meta(id);
    let Some(path) = cli::find(m.cli, &settings.cli_path) else {
        let _ = open::that(m.install_url);
        return Err(format!("`{}` not found, opening install instructions", m.cli));
    };
    cli::open_in_terminal(&format!("Redline - {verb} {}", id.name()), &path, args)
}
