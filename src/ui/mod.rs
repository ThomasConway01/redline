//! User interface: pages and shared building blocks.

pub mod history;
pub mod mini;
pub mod overview;
pub mod provider;
pub mod settings;
pub mod widgets;

use egui::{Color32, CornerRadius, Frame, Margin, RichText, Stroke, Ui};

use crate::config::Config;
use crate::format;
use crate::history::Report;
use crate::model::{PROVIDERS, ProviderId, Snapshot, Status};
use crate::providers;
use crate::theme::{self, Palette, alpha};
use widgets::{GaugeArgs, Kind};

/// Height of a provider card body, so cards line up regardless of content.
const CARD_BODY: f32 = 448.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Overview,
    Provider(ProviderId),
    History,
    Settings,
}

impl Page {
    pub fn from_name(s: &str) -> Option<Page> {
        Some(match s.to_lowercase().as_str() {
            "overview" => Page::Overview,
            "claude" => Page::Provider(ProviderId::Claude),
            "codex" => Page::Provider(ProviderId::Codex),
            "antigravity" => Page::Provider(ProviderId::Antigravity),
            "history" => Page::History,
            "settings" => Page::Settings,
            _ => return None,
        })
    }
}

/// Things a page asks the app to do.
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    Refresh(Option<ProviderId>),
    SignIn(ProviderId),
    SignOut(ProviderId),
    Open(String),
    Go(Page),
    ToggleMini,
    Rescan,
    Toast(String),
    ReloadThemes,
    ExportTheme,
}

/// Everything a page needs to draw itself.
pub struct View<'a> {
    pub t: &'static Palette,
    pub cfg: &'a mut Config,
    pub snaps: &'a [Snapshot; PROVIDERS],
    pub errors: &'a [Option<String>; PROVIDERS],
    pub busy: [bool; PROVIDERS],
    pub history: &'a Report,
    pub history_ready: bool,
    pub actions: Vec<Action>,
    pub demo: bool,
    pub config_changed: bool,
    /// Port the local API is serving on, if it's running.
    pub api_running: Option<u16>,
    pub api_error: Option<String>,
}

impl View<'_> {
    pub fn snap(&self, id: ProviderId) -> &Snapshot {
        &self.snaps[id.index()]
    }

    pub fn act(&mut self, a: Action) {
        self.actions.push(a);
    }

    pub fn email(&self, e: &str) -> String {
        if self.cfg.privacy { format::mask_email(e) } else { e.to_string() }
    }
}

pub fn card<R>(ui: &mut Ui, t: &Palette, add: impl FnOnce(&mut Ui) -> R) -> R {
    Frame::new()
        .fill(t.surface)
        .stroke(Stroke::new(1.0, t.border))
        .corner_radius(CornerRadius::same(if t.minimal() { 10 } else { 16 }))
        .inner_margin(Margin::same(20))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        })
        .inner
}

pub fn card_title(ui: &mut Ui, t: &Palette, title: &str, sub: &str) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(title).font(theme::semibold(15.0)).color(t.text));
        if !sub.is_empty() {
            ui.label(RichText::new(sub).font(theme::regular(12.5)).color(t.text_faint));
        }
    });
    ui.add_space(6.0);
}

pub fn page_header(ui: &mut Ui, t: &Palette, title: &str, sub: &str) {
    ui.label(RichText::new(title).font(theme::heavy(28.0)).color(t.text));
    if !sub.is_empty() {
        ui.add_space(-2.0);
        ui.label(RichText::new(sub).font(theme::regular(14.0)).color(t.text_dim));
    }
    ui.add_space(14.0);
}

/// Lay out `n` equal-width columns that wrap when the window is narrow.
pub fn responsive_columns(ui: &mut Ui, min_col: f32, count: usize, mut add: impl FnMut(&mut Ui, usize)) {
    let w = ui.available_width();
    let per_row = ((w / min_col).floor() as usize).clamp(1, count.max(1));
    let mut i = 0;
    while i < count {
        let n = per_row.min(count - i);
        ui.columns(per_row, |cols| {
            for (k, col) in cols.iter_mut().enumerate().take(n) {
                add(col, i + k);
            }
        });
        i += n;
        if i < count {
            ui.add_space(4.0);
        }
    }
}

/// Where the provider's CLI lives, for display: the home folder is shortened
/// to `~` so screenshots never leak a username. Demo mode shows a made-up path.
pub fn cli_display(v: &View<'_>, id: ProviderId) -> Option<String> {
    let cli = providers::meta(id).cli;
    if v.demo {
        return Some(format!("~/.local/bin/{cli}"));
    }
    let path = providers::locate(id, v.cfg.provider(id))?.display().to_string();
    let home = dirs::home_dir().map(|h| h.display().to_string()).unwrap_or_default();
    Some(match path.strip_prefix(&home) {
        Some(rest) if !home.is_empty() => format!("~{rest}"),
        _ => path,
    })
}

pub fn status_text(s: &Status) -> &'static str {
    match s {
        Status::Loading => "Checking…",
        Status::Ok => "Live",
        Status::NotInstalled => "Not installed",
        Status::SignedOut => "Signed out",
        Status::Expired => "Session expired",
        Status::Error(_) => "Error",
    }
}

pub fn status_color(t: &Palette, snap: &Snapshot) -> Color32 {
    match &snap.status {
        Status::Ok if snap.offline => t.warn,
        Status::Ok => t.ok,
        Status::Loading => t.text_faint,
        Status::Error(_) | Status::Expired => t.danger,
        Status::NotInstalled | Status::SignedOut => t.text_faint,
    }
}

/// The call-to-action for a provider that isn't showing data yet.
pub fn provider_cta(ui: &mut Ui, v: &mut View<'_>, id: ProviderId) {
    let t = v.t;
    let s = v.snap(id).status.clone();
    let meta = providers::meta(id);
    match s {
        Status::NotInstalled => {
            if widgets::button(ui, t, meta.install_hint, Kind::Primary).clicked() {
                v.act(Action::Open(meta.install_url.into()));
            }
        }
        Status::SignedOut => {
            if widgets::button(ui, t, &format!("Sign in to {}", id.name()), Kind::Primary).clicked() {
                v.act(Action::SignIn(id));
            }
        }
        Status::Expired => {
            if widgets::button(ui, t, "Sign in again", Kind::Primary).clicked() {
                v.act(Action::SignIn(id));
            }
        }
        Status::Error(_) if widgets::button(ui, t, "Retry", Kind::Ghost).clicked() => {
            v.act(Action::Refresh(Some(id)));
        }
        _ => {}
    }
}

/// Explanatory line for non-OK states.
pub fn status_blurb(s: &Snapshot) -> String {
    let m = providers::meta(s.provider);
    match &s.status {
        Status::Loading => "Reading usage…".into(),
        Status::NotInstalled => format!("Redline couldn't find `{}` on this computer.", m.cli),
        Status::SignedOut => format!("Sign in with `{} {}` and Redline picks it up automatically.", m.cli, m.sign_in.join(" ")),
        Status::Expired => "Your login expired. Sign in again to keep the numbers live.".into(),
        Status::Error(e) => e.clone(),
        Status::Ok => String::new(),
    }
}

/// The large provider card used on the Overview.
pub fn provider_card(ui: &mut Ui, v: &mut View<'_>, id: ProviderId) {
    let t = v.t;
    let snap = v.snap(id).clone();
    let busy = v.busy[id.index()];
    let color = t.provider(id);
    card(ui, t, |ui| {
        let body_top = ui.cursor().top();
        // Header.
        ui.horizontal(|ui| {
            widgets::dot(ui, color, 5.0);
            ui.label(RichText::new(id.name()).font(theme::semibold(16.0)).color(t.text));
            ui.label(RichText::new(id.vendor()).font(theme::regular(12.5)).color(t.text_faint));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if let Some(plan) = &snap.account.plan {
                    widgets::pill(ui, plan, color, alpha(color, 0.14));
                }
            });
        });
        ui.add_space(8.0);

        let head = snap.headline();
        let ok = snap.status.is_ok();
        let caption = head.map(|l| l.full_label()).unwrap_or_else(|| status_text(&snap.status).to_string());
        let sub = head.and_then(|l| l.resets_at).map(|r| format!("resets in {}", format::until(r))).unwrap_or_default();
        ui.vertical_centered(|ui| {
            widgets::gauge(
                ui,
                t,
                GaugeArgs {
                    id: ui.scope_id().with(("gauge", id)),
                    diameter: 196.0,
                    pct: if ok { head.map(|l| l.used_pct) } else { None },
                    color,
                    warn_at: v.cfg.warn_at,
                    critical_at: v.cfg.critical_at,
                    caption: &caption,
                    sub: &sub,
                },
            );
        });
        ui.add_space(6.0);

        if ok {
            for l in snap.limits.iter().take(4) {
                limit_row(ui, t, l, color, v.cfg.warn_at, v.cfg.critical_at);
            }
            if snap.limits.len() > 4 && ui.link(RichText::new(format!("+{} more", snap.limits.len() - 4)).color(t.text_dim)).clicked() {
                v.act(Action::Go(Page::Provider(id)));
            }
            if snap.limits.is_empty() {
                ui.label(RichText::new("No limits reported for this plan.").color(t.text_dim));
            }
        } else {
            ui.vertical_centered(|ui| {
                ui.label(RichText::new(status_blurb(&snap)).font(theme::regular(13.0)).color(t.text_dim));
                ui.add_space(6.0);
                provider_cta(ui, v, id);
            });
        }

        // Footer.
        let used = ui.cursor().top() - body_top;
        ui.add_space((CARD_BODY - used).max(0.0));
        ui.separator();
        ui.horizontal(|ui| {
            let sc = status_color(t, &snap);
            widgets::dot(ui, sc, 3.5);
            let label = if snap.offline { "Offline snapshot".to_string() } else { status_text(&snap.status).to_string() };
            ui.label(RichText::new(label).font(theme::semibold(12.0)).color(t.text_dim));
            if matches!(snap.status, Status::Ok) {
                ui.label(RichText::new(format!("· {}", format::ago(snap.fetched_at))).font(theme::regular(12.0)).color(t.text_faint));
            }
            if let Some(e) = &v.errors[id.index()] {
                ui.label(RichText::new("· refresh failed").font(theme::regular(12.0)).color(t.warn)).on_hover_text(e);
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if busy {
                    ui.add(egui::Spinner::new().size(14.0).color(t.text_faint));
                } else if widgets::icon_button(ui, t, widgets::Icon::Refresh, "Refresh now").clicked() {
                    v.act(Action::Refresh(Some(id)));
                }
                if widgets::icon_button(ui, t, widgets::Icon::External, "Details").clicked() {
                    v.act(Action::Go(Page::Provider(id)));
                }
            });
        });
    });
}

/// One limit as a labelled bar with its reset countdown.
pub fn limit_row(ui: &mut Ui, t: &Palette, l: &crate::model::Limit, base: Color32, warn_at: f32, crit_at: f32) {
    let col = t.level(l.used_pct, base, warn_at, crit_at);
    ui.horizontal(|ui| {
        ui.label(RichText::new(l.full_label()).font(theme::semibold(12.5)).color(t.text));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(RichText::new(format::pct(l.used_pct)).font(theme::semibold(12.5)).color(col));
            if let Some(r) = l.resets_at {
                ui.label(RichText::new(format!("resets {}", format::until(r))).font(theme::regular(11.5)).color(t.text_faint))
                    .on_hover_text(format::reset_clock(r));
            }
        });
    });
    let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 6.0), egui::Sense::hover());
    widgets::bar(ui.painter(), rect, l.used_pct, col, t.surface2);
    ui.add_space(4.0);
}

/// Small stat tile.
pub fn stat(ui: &mut Ui, t: &Palette, label: &str, value: &str, sub: &str, accent: Color32) {
    card(ui, t, |ui| {
        ui.label(RichText::new(label.to_uppercase()).font(theme::semibold(10.5)).color(t.text_faint));
        ui.add_space(2.0);
        ui.label(RichText::new(value).font(theme::heavy(26.0)).color(t.text));
        ui.horizontal(|ui| {
            widgets::dot(ui, accent, 3.0);
            ui.label(RichText::new(sub).font(theme::regular(12.0)).color(t.text_dim));
        });
    });
}
