//! User settings, persisted as JSON in the OS config directory.
//!
//! Redline never stores credentials: only preferences live here.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::model::ProviderId;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct ProviderSettings {
    pub enabled: bool,
    /// Optional explicit path to the vendor CLI (`claude`, `codex`, `agy`).
    pub cli_path: String,
}

impl Default for ProviderSettings {
    fn default() -> Self {
        Self { enabled: true, cli_path: String::new() }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Config {
    pub theme: String,
    pub refresh_secs: u64,
    pub ui_scale: f32,
    /// Hide e-mail addresses (handy for screenshots & streaming).
    pub privacy: bool,
    pub notifications: bool,
    pub warn_at: f32,
    pub critical_at: f32,
    pub history_days: u32,
    /// Serve usage on http://127.0.0.1:{api_port} (Stream Deck, OBS, scripts).
    pub api_enabled: bool,
    pub api_port: u16,
    pub claude: ProviderSettings,
    pub codex: ProviderSettings,
    pub antigravity: ProviderSettings,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            theme: "redline".into(),
            refresh_secs: 120,
            ui_scale: 1.0,
            privacy: false,
            notifications: true,
            warn_at: 80.0,
            critical_at: 95.0,
            history_days: 30,
            api_enabled: false,
            api_port: crate::api::DEFAULT_PORT,
            claude: ProviderSettings::default(),
            codex: ProviderSettings::default(),
            antigravity: ProviderSettings::default(),
        }
    }
}

impl Config {
    pub fn provider(&self, id: ProviderId) -> &ProviderSettings {
        match id {
            ProviderId::Claude => &self.claude,
            ProviderId::Codex => &self.codex,
            ProviderId::Antigravity => &self.antigravity,
        }
    }

    pub fn provider_mut(&mut self, id: ProviderId) -> &mut ProviderSettings {
        match id {
            ProviderId::Claude => &mut self.claude,
            ProviderId::Codex => &mut self.codex,
            ProviderId::Antigravity => &mut self.antigravity,
        }
    }

    /// `REDLINE_CONFIG_DIR` if set (portable installs, testing), otherwise
    /// `%APPDATA%\Redline`, `~/Library/Application Support/Redline` or `~/.config/Redline`.
    pub fn dir() -> Option<PathBuf> {
        std::env::var_os("REDLINE_CONFIG_DIR").map(PathBuf::from).or_else(|| dirs::config_dir().map(|d| d.join("Redline")))
    }

    fn path() -> Option<PathBuf> {
        Self::dir().map(|d| d.join("config.json"))
    }

    pub fn load() -> Self {
        Self::path().and_then(|p| std::fs::read_to_string(p).ok()).and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
    }

    pub fn save(&self) {
        let Some(path) = Self::path() else { return };
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            // Write atomically so a crash never leaves a half-written file.
            let tmp = path.with_extension("json.tmp");
            if std::fs::write(&tmp, json).is_ok() {
                let _ = std::fs::rename(&tmp, &path);
            }
        }
    }
}
