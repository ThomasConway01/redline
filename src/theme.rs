//! Themes, typography and egui styling.
//!
//! A theme is just a [`Palette`]. Add one to [`THEMES`] and it shows up in
//! Settings automatically.

use std::sync::Arc;

use egui::{Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Shadow, Stroke, TextStyle, Theme};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    pub id: &'static str,
    pub name: &'static str,
    pub dark: bool,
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
        id: "midnight",
        name: "Midnight",
        dark: true,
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
];

pub fn by_id(id: &str) -> &'static Palette {
    THEMES.iter().find(|t| t.id == id).unwrap_or(&THEMES[0])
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
