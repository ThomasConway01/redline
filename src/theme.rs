//! Themes, typography and egui styling.
//!
//! A theme is just a [`Palette`]. Add one to [`THEMES`] and it shows up in
//! Settings automatically. Users can add their own as JSON files in
//! `<config dir>/themes/` (see `docs/THEMES.md`).

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, RwLock};

use egui::{Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Shadow, Stroke, TextStyle, Theme};
use serde::{Deserialize, Serialize};

/// How much decoration a theme wants.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Style {
    /// Glow, tick marks and a tachometer red zone.
    #[default]
    Rich,
    /// Flat and quiet: thin gauges, no glow, no ticks.
    Minimal,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    pub id: &'static str,
    pub name: &'static str,
    pub dark: bool,
    pub style: Style,
    /// Window background.
    pub bg: Color32,
    pub sidebar: Color32,
    /// Cards.
    pub surface: Color32,
    /// Tracks, inputs, insets.
    pub surface2: Color32,
    pub border: Color32,
    pub text: Color32,
    pub text_dim: Color32,
    pub text_faint: Color32,
    pub accent: Color32,
    pub ok: Color32,
    pub warn: Color32,
    pub danger: Color32,
    pub claude: Color32,
    pub codex: Color32,
    pub antigravity: Color32,
}

const fn hex(c: u32) -> Color32 {
    Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

pub const THEMES: &[Palette] = &[
    Palette {
        id: "redline",
        name: "Redline",
        dark: true,
        style: Style::Rich,
        bg: hex(0x0A0A0D),
        sidebar: hex(0x0E0E12),
        surface: hex(0x141419),
        surface2: hex(0x1D1D24),
        border: hex(0x25252E),
        text: hex(0xF4F4F6),
        text_dim: hex(0xA1A1AA),
        text_faint: hex(0x5E5E69),
        accent: hex(0xFF3B47),
        ok: hex(0x34D399),
        warn: hex(0xFBBF24),
        danger: hex(0xFF3B47),
        claude: hex(0xE08A62),
        codex: hex(0x7C9BFF),
        antigravity: hex(0x2DD4BF),
    },
    Palette {
        id: "minimal",
        name: "Minimal",
        dark: true,
        style: Style::Minimal,
        bg: hex(0x0B0B0C),
        sidebar: hex(0x0B0B0C),
        surface: hex(0x111113),
        surface2: hex(0x1C1C1F),
        border: hex(0x1F1F23),
        text: hex(0xEDEDEF),
        text_dim: hex(0x8E8E95),
        text_faint: hex(0x55555C),
        accent: hex(0xEDEDEF),
        ok: hex(0x8BD5B5),
        warn: hex(0xE5C07B),
        danger: hex(0xF26D6D),
        claude: hex(0xD9A38A),
        codex: hex(0x9DB2F0),
        antigravity: hex(0x88CFC4),
    },
    Palette {
        id: "minimal-light",
        name: "Minimal Light",
        dark: false,
        style: Style::Minimal,
        bg: hex(0xFFFFFF),
        sidebar: hex(0xFAFAFA),
        surface: hex(0xFFFFFF),
        surface2: hex(0xF1F1F3),
        border: hex(0xE7E7EA),
        text: hex(0x111113),
        text_dim: hex(0x6B6B73),
        text_faint: hex(0xA5A5AD),
        accent: hex(0x111113),
        ok: hex(0x15803D),
        warn: hex(0xB45309),
        danger: hex(0xDC2626),
        claude: hex(0xB8613D),
        codex: hex(0x3D5FD9),
        antigravity: hex(0x0F8A7E),
    },
    Palette {
        id: "midnight",
        name: "Midnight",
        dark: true,
        style: Style::Rich,
        bg: hex(0x0B1020),
        sidebar: hex(0x0E1428),
        surface: hex(0x131A33),
        surface2: hex(0x1B2444),
        border: hex(0x26304F),
        text: hex(0xE8ECF8),
        text_dim: hex(0x9AA5C4),
        text_faint: hex(0x5B6687),
        accent: hex(0x8B7CFF),
        ok: hex(0x4ADE80),
        warn: hex(0xFACC15),
        danger: hex(0xFB7185),
        claude: hex(0xF4A27A),
        codex: hex(0x60A5FA),
        antigravity: hex(0x34D399),
    },
    Palette {
        id: "graphite",
        name: "Graphite",
        dark: true,
        style: Style::Rich,
        bg: hex(0x18181B),
        sidebar: hex(0x1C1C20),
        surface: hex(0x232328),
        surface2: hex(0x2D2D33),
        border: hex(0x37373F),
        text: hex(0xFAFAFA),
        text_dim: hex(0xA1A1AA),
        text_faint: hex(0x6B6B75),
        accent: hex(0xE4E4E7),
        ok: hex(0x86EFAC),
        warn: hex(0xFDE68A),
        danger: hex(0xFCA5A5),
        claude: hex(0xF0B08F),
        codex: hex(0xA5B4FC),
        antigravity: hex(0x99F6E4),
    },
    Palette {
        id: "daylight",
        name: "Daylight",
        dark: false,
        style: Style::Rich,
        bg: hex(0xF4F5F7),
        sidebar: hex(0xEDEEF1),
        surface: hex(0xFFFFFF),
        surface2: hex(0xEEF0F3),
        border: hex(0xE1E4E9),
        text: hex(0x101318),
        text_dim: hex(0x5B6270),
        text_faint: hex(0x9AA1AD),
        accent: hex(0xE11D2E),
        ok: hex(0x059669),
        warn: hex(0xD97706),
        danger: hex(0xE11D2E),
        claude: hex(0xC4643C),
        codex: hex(0x3B63E0),
        antigravity: hex(0x0D9488),
    },
    Palette {
        id: "paper",
        name: "Paper",
        dark: false,
        style: Style::Rich,
        bg: hex(0xF3EFE6),
        sidebar: hex(0xEBE6DA),
        surface: hex(0xFBF9F4),
        surface2: hex(0xEDE8DC),
        border: hex(0xDDD6C6),
        text: hex(0x2A2620),
        text_dim: hex(0x6E6656),
        text_faint: hex(0xA39A86),
        accent: hex(0xC2410C),
        ok: hex(0x4D7C0F),
        warn: hex(0xB45309),
        danger: hex(0xB91C1C),
        claude: hex(0xC2410C),
        codex: hex(0x1D4ED8),
        antigravity: hex(0x0F766E),
    },
    Palette {
        id: "nord",
        name: "Nord",
        dark: true,
        style: Style::Rich,
        bg: hex(0x2E3440),
        sidebar: hex(0x2B303B),
        surface: hex(0x3B4252),
        surface2: hex(0x434C5E),
        border: hex(0x4C566A),
        text: hex(0xECEFF4),
        text_dim: hex(0xD8DEE9),
        text_faint: hex(0x8892A6),
        accent: hex(0x88C0D0),
        ok: hex(0xA3BE8C),
        warn: hex(0xEBCB8B),
        danger: hex(0xBF616A),
        claude: hex(0xD08770),
        codex: hex(0x81A1C1),
        antigravity: hex(0x8FBCBB),
    },
    Palette {
        id: "dracula",
        name: "Dracula",
        dark: true,
        style: Style::Rich,
        bg: hex(0x21222C),
        sidebar: hex(0x1E1F29),
        surface: hex(0x282A36),
        surface2: hex(0x343746),
        border: hex(0x44475A),
        text: hex(0xF8F8F2),
        text_dim: hex(0xC9CBD9),
        text_faint: hex(0x6272A4),
        accent: hex(0xBD93F9),
        ok: hex(0x50FA7B),
        warn: hex(0xF1FA8C),
        danger: hex(0xFF5555),
        claude: hex(0xFFB86C),
        codex: hex(0x8BE9FD),
        antigravity: hex(0xFF79C6),
    },
    Palette {
        id: "catppuccin-mocha",
        name: "Catppuccin Mocha",
        dark: true,
        style: Style::Rich,
        bg: hex(0x181825),
        sidebar: hex(0x11111B),
        surface: hex(0x1E1E2E),
        surface2: hex(0x313244),
        border: hex(0x313244),
        text: hex(0xCDD6F4),
        text_dim: hex(0xA6ADC8),
        text_faint: hex(0x6C7086),
        accent: hex(0xCBA6F7),
        ok: hex(0xA6E3A1),
        warn: hex(0xF9E2AF),
        danger: hex(0xF38BA8),
        claude: hex(0xFAB387),
        codex: hex(0x89B4FA),
        antigravity: hex(0x94E2D5),
    },
    Palette {
        id: "catppuccin-latte",
        name: "Catppuccin Latte",
        dark: false,
        style: Style::Rich,
        bg: hex(0xE6E9EF),
        sidebar: hex(0xDCE0E8),
        surface: hex(0xEFF1F5),
        surface2: hex(0xDCE0E8),
        border: hex(0xCCD0DA),
        text: hex(0x4C4F69),
        text_dim: hex(0x6C6F85),
        text_faint: hex(0x9CA0B0),
        accent: hex(0x8839EF),
        ok: hex(0x40A02B),
        warn: hex(0xDF8E1D),
        danger: hex(0xD20F39),
        claude: hex(0xFE640B),
        codex: hex(0x1E66F5),
        antigravity: hex(0x179299),
    },
    Palette {
        id: "tokyo-night",
        name: "Tokyo Night",
        dark: true,
        style: Style::Rich,
        bg: hex(0x16161E),
        sidebar: hex(0x13131A),
        surface: hex(0x1A1B26),
        surface2: hex(0x24283B),
        border: hex(0x292E42),
        text: hex(0xC0CAF5),
        text_dim: hex(0xA9B1D6),
        text_faint: hex(0x565F89),
        accent: hex(0x7AA2F7),
        ok: hex(0x9ECE6A),
        warn: hex(0xE0AF68),
        danger: hex(0xF7768E),
        claude: hex(0xFF9E64),
        codex: hex(0xBB9AF7),
        antigravity: hex(0x7DCFFF),
    },
    Palette {
        id: "gruvbox",
        name: "Gruvbox",
        dark: true,
        style: Style::Rich,
        bg: hex(0x1D2021),
        sidebar: hex(0x1A1C1D),
        surface: hex(0x282828),
        surface2: hex(0x3C3836),
        border: hex(0x504945),
        text: hex(0xEBDBB2),
        text_dim: hex(0xBDAE93),
        text_faint: hex(0x7C6F64),
        accent: hex(0xFE8019),
        ok: hex(0xB8BB26),
        warn: hex(0xFABD2F),
        danger: hex(0xFB4934),
        claude: hex(0xFE8019),
        codex: hex(0x83A598),
        antigravity: hex(0x8EC07C),
    },
    Palette {
        id: "rose-pine",
        name: "Rosé Pine",
        dark: true,
        style: Style::Rich,
        bg: hex(0x191724),
        sidebar: hex(0x16141F),
        surface: hex(0x1F1D2E),
        surface2: hex(0x26233A),
        border: hex(0x2A2740),
        text: hex(0xE0DEF4),
        text_dim: hex(0x908CAA),
        text_faint: hex(0x6E6A86),
        accent: hex(0xEBBCBA),
        ok: hex(0x9CCFD8),
        warn: hex(0xF6C177),
        danger: hex(0xEB6F92),
        claude: hex(0xF6C177),
        codex: hex(0xC4A7E7),
        antigravity: hex(0x9CCFD8),
    },
    Palette {
        id: "solarized-light",
        name: "Solarized Light",
        dark: false,
        style: Style::Rich,
        bg: hex(0xEEE8D5),
        sidebar: hex(0xE6DFC8),
        surface: hex(0xFDF6E3),
        surface2: hex(0xEEE8D5),
        border: hex(0xDDD6C1),
        text: hex(0x073642),
        text_dim: hex(0x586E75),
        text_faint: hex(0x93A1A1),
        accent: hex(0x268BD2),
        ok: hex(0x859900),
        warn: hex(0xB58900),
        danger: hex(0xDC322F),
        claude: hex(0xCB4B16),
        codex: hex(0x6C71C4),
        antigravity: hex(0x2AA198),
    },
    Palette {
        id: "synthwave",
        name: "Synthwave",
        dark: true,
        style: Style::Rich,
        bg: hex(0x120A21),
        sidebar: hex(0x0F081C),
        surface: hex(0x1B1030),
        surface2: hex(0x281846),
        border: hex(0x36205C),
        text: hex(0xF7F1FF),
        text_dim: hex(0xC4B5E8),
        text_faint: hex(0x7A69A3),
        accent: hex(0xFF2E97),
        ok: hex(0x72F1B8),
        warn: hex(0xFEDE5D),
        danger: hex(0xFE4450),
        claude: hex(0xFF8B39),
        codex: hex(0x36F9F6),
        antigravity: hex(0x72F1B8),
    },
    Palette {
        id: "phosphor",
        name: "Phosphor",
        dark: true,
        style: Style::Rich,
        bg: hex(0x050805),
        sidebar: hex(0x070B07),
        surface: hex(0x0B120B),
        surface2: hex(0x122012),
        border: hex(0x1A2E1A),
        text: hex(0xC8FFC8),
        text_dim: hex(0x7FD07F),
        text_faint: hex(0x3F7A3F),
        accent: hex(0x39FF14),
        ok: hex(0x39FF14),
        warn: hex(0xE6FF4D),
        danger: hex(0xFF4D4D),
        claude: hex(0xB8FF9E),
        codex: hex(0x5CFFB0),
        antigravity: hex(0x9DFF3B),
    },
    Palette {
        id: "github-dark",
        name: "GitHub Dark",
        dark: true,
        style: Style::Minimal,
        bg: hex(0x0D1117),
        sidebar: hex(0x010409),
        surface: hex(0x161B22),
        surface2: hex(0x21262D),
        border: hex(0x30363D),
        text: hex(0xE6EDF3),
        text_dim: hex(0x9198A1),
        text_faint: hex(0x6E7681),
        accent: hex(0x2F81F7),
        ok: hex(0x3FB950),
        warn: hex(0xD29922),
        danger: hex(0xF85149),
        claude: hex(0xDB6D28),
        codex: hex(0x58A6FF),
        antigravity: hex(0x39C5BB),
    },
    Palette {
        id: "github-light",
        name: "GitHub Light",
        dark: false,
        style: Style::Minimal,
        bg: hex(0xF6F8FA),
        sidebar: hex(0xF6F8FA),
        surface: hex(0xFFFFFF),
        surface2: hex(0xEFF2F5),
        border: hex(0xD1D9E0),
        text: hex(0x1F2328),
        text_dim: hex(0x59636E),
        text_faint: hex(0x818B98),
        accent: hex(0x0969DA),
        ok: hex(0x1A7F37),
        warn: hex(0x9A6700),
        danger: hex(0xD1242F),
        claude: hex(0xBC4C00),
        codex: hex(0x0969DA),
        antigravity: hex(0x1B7C83),
    },
    Palette {
        id: "one-dark",
        name: "One Dark",
        dark: true,
        style: Style::Rich,
        bg: hex(0x21252B),
        sidebar: hex(0x1E2227),
        surface: hex(0x282C34),
        surface2: hex(0x31353F),
        border: hex(0x3A3F4B),
        text: hex(0xDCDFE4),
        text_dim: hex(0xABB2BF),
        text_faint: hex(0x5C6370),
        accent: hex(0x61AFEF),
        ok: hex(0x98C379),
        warn: hex(0xE5C07B),
        danger: hex(0xE06C75),
        claude: hex(0xD19A66),
        codex: hex(0x61AFEF),
        antigravity: hex(0x56B6C2),
    },
    Palette {
        id: "monokai",
        name: "Monokai",
        dark: true,
        style: Style::Rich,
        bg: hex(0x1E1F1C),
        sidebar: hex(0x1A1B18),
        surface: hex(0x272822),
        surface2: hex(0x34352F),
        border: hex(0x3E3D32),
        text: hex(0xF8F8F2),
        text_dim: hex(0xCFCFC2),
        text_faint: hex(0x75715E),
        accent: hex(0xF92672),
        ok: hex(0xA6E22E),
        warn: hex(0xE6DB74),
        danger: hex(0xF92672),
        claude: hex(0xFD971F),
        codex: hex(0x66D9EF),
        antigravity: hex(0xA6E22E),
    },
    Palette {
        id: "everforest",
        name: "Everforest",
        dark: true,
        style: Style::Rich,
        bg: hex(0x272E33),
        sidebar: hex(0x232A2E),
        surface: hex(0x2E383C),
        surface2: hex(0x374145),
        border: hex(0x414B50),
        text: hex(0xD3C6AA),
        text_dim: hex(0x9DA9A0),
        text_faint: hex(0x7A8478),
        accent: hex(0xA7C080),
        ok: hex(0xA7C080),
        warn: hex(0xDBBC7F),
        danger: hex(0xE67E80),
        claude: hex(0xE69875),
        codex: hex(0x7FBBB3),
        antigravity: hex(0x83C092),
    },
    Palette {
        id: "kanagawa",
        name: "Kanagawa",
        dark: true,
        style: Style::Rich,
        bg: hex(0x16161D),
        sidebar: hex(0x13131A),
        surface: hex(0x1F1F28),
        surface2: hex(0x2A2A37),
        border: hex(0x363646),
        text: hex(0xDCD7BA),
        text_dim: hex(0xC8C093),
        text_faint: hex(0x727169),
        accent: hex(0x957FB8),
        ok: hex(0x98BB6C),
        warn: hex(0xE6C384),
        danger: hex(0xFF5D62),
        claude: hex(0xFFA066),
        codex: hex(0x7E9CD8),
        antigravity: hex(0x7AA89F),
    },
    Palette {
        id: "sakura",
        name: "Sakura",
        dark: false,
        style: Style::Rich,
        bg: hex(0xFDF2F5),
        sidebar: hex(0xFAE8EE),
        surface: hex(0xFFFAFB),
        surface2: hex(0xF7E1E8),
        border: hex(0xF0D3DD),
        text: hex(0x3D2A33),
        text_dim: hex(0x7A5C69),
        text_faint: hex(0xB496A3),
        accent: hex(0xE0557F),
        ok: hex(0x3E9B6E),
        warn: hex(0xC98A1B),
        danger: hex(0xD6334F),
        claude: hex(0xD9683E),
        codex: hex(0x5B6BD6),
        antigravity: hex(0x2A9D8F),
    },
    Palette {
        id: "high-contrast",
        name: "High Contrast",
        dark: true,
        style: Style::Minimal,
        bg: hex(0x000000),
        sidebar: hex(0x000000),
        surface: hex(0x000000),
        surface2: hex(0x1A1A1A),
        border: hex(0x8A8A8A),
        text: hex(0xFFFFFF),
        text_dim: hex(0xE0E0E0),
        text_faint: hex(0xB3B3B3),
        accent: hex(0xFFD60A),
        ok: hex(0x00FF7F),
        warn: hex(0xFFD60A),
        danger: hex(0xFF4040),
        claude: hex(0xFF9F43),
        codex: hex(0x4DA3FF),
        antigravity: hex(0x00E5D4),
    },
];

/// Themes loaded from the user's themes folder (see [`load_custom`]).
static CUSTOM: RwLock<Vec<&'static Palette>> = RwLock::new(Vec::new());

/// Built-in themes followed by the user's own.
pub fn all() -> Vec<&'static Palette> {
    let mut v: Vec<&'static Palette> = THEMES.iter().collect();
    if let Ok(c) = CUSTOM.read() {
        v.extend(c.iter().copied());
    }
    v
}

pub fn custom_count() -> usize {
    CUSTOM.read().map(|c| c.len()).unwrap_or(0)
}

pub fn by_id(id: &str) -> &'static Palette {
    if let Some(t) = THEMES.iter().find(|t| t.id == id) {
        return t;
    }
    CUSTOM.read().ok().and_then(|c| c.iter().copied().find(|t| t.id == id)).unwrap_or(&THEMES[0])
}

// ------------------------------------------------------------ custom themes

/// `<config dir>/themes`: drop `*.json` theme files here.
pub fn themes_dir() -> Option<PathBuf> {
    crate::config::Config::dir().map(|d| d.join("themes"))
}

/// The on-disk format of a custom theme. Every field is optional: missing
/// colours come from `base`, a built-in theme id.
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ThemeFile {
    pub name: String,
    pub base: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dark: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub style: Option<Style>,
    pub colors: BTreeMap<String, String>,
}

const COLOR_KEYS: [&str; 15] = [
    "bg",
    "sidebar",
    "surface",
    "surface2",
    "border",
    "text",
    "text_dim",
    "text_faint",
    "accent",
    "ok",
    "warn",
    "danger",
    "claude",
    "codex",
    "antigravity",
];

impl Palette {
    fn color_mut(&mut self, key: &str) -> Option<&mut Color32> {
        Some(match key {
            "bg" => &mut self.bg,
            "sidebar" => &mut self.sidebar,
            "surface" => &mut self.surface,
            "surface2" => &mut self.surface2,
            "border" => &mut self.border,
            "text" => &mut self.text,
            "text_dim" => &mut self.text_dim,
            "text_faint" => &mut self.text_faint,
            "accent" => &mut self.accent,
            "ok" => &mut self.ok,
            "warn" => &mut self.warn,
            "danger" => &mut self.danger,
            "claude" => &mut self.claude,
            "codex" => &mut self.codex,
            "antigravity" => &mut self.antigravity,
            _ => return None,
        })
    }

    /// This palette as a theme file, ready to tweak and share.
    pub fn to_file(self) -> ThemeFile {
        let mut copy = self;
        let colors = COLOR_KEYS.iter().map(|k| (k.to_string(), to_hex(*copy.color_mut(k).expect("known key")))).collect();
        // `base` must name a built-in theme; a custom one falls back to the neutral pair.
        let base = if THEMES.iter().any(|t| t.id == self.id) {
            self.id
        } else if self.dark {
            "minimal"
        } else {
            "minimal-light"
        };
        let name = if self.name.ends_with("(custom)") { self.name.to_string() } else { format!("{} (custom)", self.name) };
        ThemeFile { name, base: base.into(), dark: Some(self.dark), style: Some(self.style), colors }
    }
}

/// `#RRGGBB` or `#RRGGBBAA`.
pub fn parse_hex(s: &str) -> Option<Color32> {
    let h = s.trim().trim_start_matches('#');
    let n = u32::from_str_radix(h, 16).ok()?;
    match h.len() {
        6 => Some(hex(n)),
        8 => Some(Color32::from_rgba_unmultiplied((n >> 24) as u8, (n >> 16) as u8, (n >> 8) as u8, n as u8)),
        _ => None,
    }
}

pub fn to_hex(c: Color32) -> String {
    format!("#{:02X}{:02X}{:02X}", c.r(), c.g(), c.b())
}

/// Turn a theme file into a palette. `id` comes from the file name.
pub fn palette_from_file(id: &str, f: &ThemeFile) -> Result<Palette, String> {
    let base = THEMES.iter().find(|t| t.id == f.base).copied().unwrap_or_else(|| {
        // No (valid) base: start from a neutral theme of the right brightness.
        if f.dark == Some(false) { *by_id("minimal-light") } else { *by_id("minimal") }
    });
    let mut p = base;
    for (k, v) in &f.colors {
        let slot = p.color_mut(k).ok_or_else(|| format!("unknown colour `{k}` (expected one of: {})", COLOR_KEYS.join(", ")))?;
        *slot = parse_hex(v).ok_or_else(|| format!("`{k}`: `{v}` is not a #RRGGBB colour"))?;
    }
    if let Some(d) = f.dark {
        p.dark = d;
    }
    if let Some(s) = f.style {
        p.style = s;
    }
    let id = if THEMES.iter().any(|t| t.id == id) { format!("custom-{id}") } else { id.to_string() };
    let name = if f.name.trim().is_empty() { id.clone() } else { f.name.trim().to_string() };
    // Themes are loaded a handful of times per run at most, so leaking the
    // strings to get `&'static str` keeps `Palette` simple and `Copy`.
    p.id = Box::leak(id.into_boxed_str());
    p.name = Box::leak(name.into_boxed_str());
    Ok(p)
}

/// (Re)load every `*.json` in the themes folder. Returns how many loaded and
/// a message per file that failed.
pub fn load_custom() -> (usize, Vec<String>) {
    let mut loaded = Vec::new();
    let mut errors = Vec::new();
    if let Some(entries) = themes_dir().and_then(|d| std::fs::read_dir(d).ok()) {
        let mut paths: Vec<PathBuf> =
            entries.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("json"))).collect();
        paths.sort();
        for path in paths {
            let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("theme").to_lowercase().replace(' ', "-");
            let file = path.file_name().and_then(|s| s.to_str()).unwrap_or_default().to_string();
            let parsed = std::fs::read_to_string(&path)
                .map_err(|e| e.to_string())
                .and_then(|s| serde_json::from_str::<ThemeFile>(&s).map_err(|e| e.to_string()))
                .and_then(|f| palette_from_file(&stem, &f));
            match parsed {
                Ok(p) => loaded.push(&*Box::leak(Box::new(p))),
                Err(e) => errors.push(format!("{file}: {e}")),
            }
        }
    }
    let n = loaded.len();
    if let Ok(mut c) = CUSTOM.write() {
        *c = loaded;
    }
    (n, errors)
}

/// Write `p` as an editable JSON file in the themes folder.
pub fn export(p: &Palette) -> Result<PathBuf, String> {
    let dir = themes_dir().ok_or("no config folder")?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let base = p.id.trim_start_matches("custom-");
    let mut path = dir.join(format!("my-{base}.json"));
    let mut n = 2;
    while path.exists() {
        path = dir.join(format!("my-{base}-{n}.json"));
        n += 1;
    }
    let json = serde_json::to_string_pretty(&p.to_file()).map_err(|e| e.to_string())?;
    std::fs::write(&path, json).map_err(|e| e.to_string())?;
    Ok(path)
}

impl Palette {
    pub fn provider(&self, id: crate::model::ProviderId) -> Color32 {
        match id {
            crate::model::ProviderId::Claude => self.claude,
            crate::model::ProviderId::Codex => self.codex,
            crate::model::ProviderId::Antigravity => self.antigravity,
        }
    }

    /// Colour for a usage percentage: provider colour until the warning
    /// threshold, then amber, then red: the redline.
    pub fn level(&self, pct: f32, base: Color32, warn_at: f32, critical_at: f32) -> Color32 {
        if pct >= critical_at {
            self.danger
        } else if pct >= warn_at {
            self.warn
        } else {
            base
        }
    }

    pub fn minimal(&self) -> bool {
        self.style == Style::Minimal
    }

    pub fn hover(&self) -> Color32 {
        mix(self.surface2, self.text, 0.06)
    }
}

/// Linear blend of two colours.
pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round().clamp(0.0, 255.0) as u8;
    Color32::from_rgba_unmultiplied(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()), l(a.a(), b.a()))
}

pub fn alpha(c: Color32, a: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (a.clamp(0.0, 1.0) * 255.0) as u8)
}

// ---------------------------------------------------------------- typography

pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let add = |fonts: &mut FontDefinitions, name: &str, bytes: &'static [u8]| {
        fonts.font_data.insert(name.to_owned(), Arc::new(FontData::from_static(bytes)));
    };
    add(&mut fonts, "Inter", include_bytes!("../assets/fonts/Inter-Regular.ttf"));
    add(&mut fonts, "Inter-SemiBold", include_bytes!("../assets/fonts/Inter-SemiBold.ttf"));
    add(&mut fonts, "Inter-ExtraBold", include_bytes!("../assets/fonts/Inter-ExtraBold.ttf"));

    let fallbacks = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    let chain = |first: &str| {
        let mut v = vec![first.to_owned()];
        v.extend(fallbacks.iter().cloned());
        v
    };
    fonts.families.insert(FontFamily::Proportional, chain("Inter"));
    fonts.families.insert(FontFamily::Name("semibold".into()), chain("Inter-SemiBold"));
    fonts.families.insert(FontFamily::Name("heavy".into()), chain("Inter-ExtraBold"));
    ctx.set_fonts(fonts);
}

pub fn regular(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

pub fn semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("semibold".into()))
}

pub fn heavy(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("heavy".into()))
}

// ------------------------------------------------------------------- styling

pub fn apply(ctx: &egui::Context, t: &Palette) {
    let theme = if t.dark { Theme::Dark } else { Theme::Light };
    let mut v = if t.dark { egui::Visuals::dark() } else { egui::Visuals::light() };
    let r = CornerRadius::same(8);

    v.panel_fill = t.bg;
    v.window_fill = t.surface;
    v.window_stroke = Stroke::new(1.0, t.border);
    v.window_corner_radius = CornerRadius::same(12);
    v.menu_corner_radius = CornerRadius::same(10);
    v.extreme_bg_color = t.surface2;
    v.text_edit_bg_color = Some(t.surface2);
    v.faint_bg_color = t.surface2;
    v.hyperlink_color = t.accent;
    v.warn_fg_color = t.warn;
    v.error_fg_color = t.danger;
    v.override_text_color = None;
    v.selection.bg_fill = alpha(t.accent, 0.35);
    v.selection.stroke = Stroke::new(1.5, t.accent);
    let shadow = Shadow { offset: [0, 8], blur: 24, spread: 0, color: Color32::from_black_alpha(if t.dark { 110 } else { 40 }) };
    v.window_shadow = shadow;
    v.popup_shadow = shadow;
    v.slider_trailing_fill = true;

    let w = &mut v.widgets;
    w.noninteractive.bg_fill = t.surface;
    w.noninteractive.weak_bg_fill = t.surface;
    w.noninteractive.bg_stroke = Stroke::new(1.0, t.border);
    w.noninteractive.fg_stroke = Stroke::new(1.0, t.text_dim);
    w.noninteractive.corner_radius = r;

    w.inactive.bg_fill = t.surface2;
    w.inactive.weak_bg_fill = t.surface2;
    w.inactive.bg_stroke = Stroke::new(1.0, t.border);
    w.inactive.fg_stroke = Stroke::new(1.0, t.text);
    w.inactive.corner_radius = r;

    w.hovered.bg_fill = t.hover();
    w.hovered.weak_bg_fill = t.hover();
    w.hovered.bg_stroke = Stroke::new(1.0, mix(t.border, t.text, 0.25));
    w.hovered.fg_stroke = Stroke::new(1.5, t.text);
    w.hovered.corner_radius = r;
    w.hovered.expansion = 0.0;

    w.active.bg_fill = mix(t.surface2, t.text, 0.12);
    w.active.weak_bg_fill = mix(t.surface2, t.text, 0.12);
    w.active.bg_stroke = Stroke::new(1.0, t.accent);
    w.active.fg_stroke = Stroke::new(1.5, t.text);
    w.active.corner_radius = r;
    w.active.expansion = 0.0;

    w.open = w.hovered;

    ctx.set_theme(theme);
    ctx.set_visuals_of(theme, v);
    ctx.all_styles_mut(|s| {
        s.text_styles = [
            (TextStyle::Heading, heavy(22.0)),
            (TextStyle::Body, regular(14.0)),
            (TextStyle::Button, semibold(13.5)),
            (TextStyle::Small, regular(11.5)),
            (TextStyle::Monospace, FontId::monospace(12.5)),
        ]
        .into();
        s.spacing.item_spacing = egui::vec2(8.0, 8.0);
        s.spacing.button_padding = egui::vec2(12.0, 6.0);
        s.spacing.interact_size.y = 28.0;
        s.spacing.slider_width = 180.0;
        s.spacing.combo_width = 180.0;
        s.spacing.scroll.bar_width = 6.0;
        s.spacing.scroll.floating = true;
        s.interaction.selectable_labels = false;
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_ids_are_unique() {
        let mut ids: Vec<_> = THEMES.iter().map(|t| t.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), THEMES.len());
    }

    #[test]
    fn custom_theme_overrides_base() {
        let f: ThemeFile = serde_json::from_str(
            r##"{ "name": "Ocean", "base": "nord", "style": "minimal", "colors": { "accent": "#00AAFF", "bg": "#001122" } }"##,
        )
        .unwrap();
        let p = palette_from_file("ocean", &f).unwrap();
        assert_eq!(p.name, "Ocean");
        assert_eq!(p.accent, hex(0x00AAFF));
        assert_eq!(p.bg, hex(0x001122));
        assert_eq!(p.text, by_id("nord").text);
        assert!(p.minimal());
    }

    #[test]
    fn custom_theme_rejects_bad_input() {
        let f: ThemeFile = serde_json::from_str(r##"{ "colors": { "accnt": "#000000" } }"##).unwrap();
        assert!(palette_from_file("x", &f).is_err());
        let f: ThemeFile = serde_json::from_str(r##"{ "colors": { "accent": "blue" } }"##).unwrap();
        assert!(palette_from_file("x", &f).is_err());
    }

    #[test]
    fn example_themes_load() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/themes");
        let mut n = 0;
        for entry in std::fs::read_dir(dir).unwrap().flatten() {
            let text = std::fs::read_to_string(entry.path()).unwrap();
            let f: ThemeFile = serde_json::from_str(&text).unwrap_or_else(|e| panic!("{:?}: {e}", entry.path()));
            palette_from_file("example", &f).unwrap_or_else(|e| panic!("{:?}: {e}", entry.path()));
            n += 1;
        }
        assert!(n >= 3);
    }

    #[test]
    fn export_round_trips() {
        let p = *by_id("dracula");
        let back = palette_from_file("my-dracula", &p.to_file()).unwrap();
        assert_eq!(back.bg, p.bg);
        assert_eq!(back.antigravity, p.antigravity);
        assert_eq!(back.style, p.style);
    }
}
