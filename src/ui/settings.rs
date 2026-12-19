//! Settings: themes, refresh, alerts, privacy and provider paths.

use egui::{CornerRadius, Rect, RichText, Sense, Stroke, StrokeKind, Ui, pos2, vec2};

use super::{Action, View, card, card_title, page_header, widgets};
use crate::config::Config;
use crate::model::{ProviderId, Status};
use crate::providers;
use crate::theme::{self, Palette, THEMES, alpha};

pub const DISCORD_URL: &str = "https://discord.gg/R6eGdTGpnB";

pub fn show(ui: &mut Ui, v: &mut View<'_>) {
    let t = v.t;
    page_header(ui, t, "Settings", "Make Redline yours. Changes save automatically.");

    card(ui, t, |ui| {
        let custom = theme::custom_count();
        let sub =
            if custom > 0 { format!("{} built in · {custom} of your own", THEMES.len()) } else { format!("{} built in", THEMES.len()) };
        card_title(ui, t, "Theme", &sub);
        theme_gallery(ui, t, v);
        ui.add_space(10.0);
        row(ui, t, "Your own themes", "Export the current theme as JSON, change any colour, press Reload. Guide: docs/THEMES.md", |ui| {
            if widgets::button(ui, t, "Reload", widgets::Kind::Ghost).clicked() {
                v.act(Action::ReloadThemes);
            }
            if widgets::button(ui, t, "Export current", widgets::Kind::Ghost).clicked() {
                v.act(Action::ExportTheme);
            }
            if let Some(dir) = theme::themes_dir()
                && widgets::button(ui, t, "Open folder", widgets::Kind::Ghost).clicked()
            {
                let _ = std::fs::create_dir_all(&dir);
                v.act(Action::Open(dir.display().to_string()));
            }
        });
        row(ui, t, "Interface scale", "Make everything bigger or smaller.", |ui| {
            let mut pct = (v.cfg.ui_scale * 100.0).round() as i32;
            let r = ui.add(egui::Slider::new(&mut pct, 80..=150).suffix("%").step_by(5.0).fixed_decimals(0));
            if r.drag_stopped() || (r.changed() && !r.dragged()) {
                v.cfg.ui_scale = pct as f32 / 100.0;
                v.config_changed = true;
            }
        });
    });
    ui.add_space(14.0);

    card(ui, t, |ui| {
        card_title(ui, t, "Behaviour", "");
        row(ui, t, "Refresh every", "How often live limits are re-read.", |ui| {
            let mut secs = v.cfg.refresh_secs;
            if widgets::segmented(ui, t, &mut secs, &[(60, "1m"), (120, "2m"), (300, "5m"), (900, "15m")]) {
                v.cfg.refresh_secs = secs;
                v.config_changed = true;
            }
        });
        row(ui, t, "Desktop alerts", "Notify me when a limit crosses a threshold.", |ui| {
            if widgets::toggle(ui, t, &mut v.cfg.notifications).changed() {
                v.config_changed = true;
            }
        });
        row(ui, t, "Warning at", "Gauges turn amber from here.", |ui| {
            let r = ui.add(egui::Slider::new(&mut v.cfg.warn_at, 50.0..=95.0).suffix("%").step_by(5.0).fixed_decimals(0));
            if r.changed() {
                v.cfg.critical_at = v.cfg.critical_at.max(v.cfg.warn_at + 5.0).min(100.0);
                v.config_changed = true;
            }
        });
        row(ui, t, "Redline at", "Gauges turn red from here.", |ui| {
            let r = ui.add(egui::Slider::new(&mut v.cfg.critical_at, 60.0..=100.0).suffix("%").step_by(1.0).fixed_decimals(0));
            if r.changed() {
                v.cfg.warn_at = v.cfg.warn_at.min(v.cfg.critical_at - 5.0);
                v.config_changed = true;
            }
        });
        row(ui, t, "Privacy mode", "Mask e-mail addresses and organisation names (great for screenshots).", |ui| {
            if widgets::toggle(ui, t, &mut v.cfg.privacy).changed() {
                v.config_changed = true;
            }
        });
        row(ui, t, "Mini mode", "A tiny always-on-top HUD. Shortcut: Ctrl+M.", |ui| {
            if widgets::button(ui, t, "Open mini mode", widgets::Kind::Ghost).clicked() {
                v.act(Action::ToggleMini);
            }
        });
    });
    ui.add_space(14.0);

    card(ui, t, |ui| {
        card_title(ui, t, "Providers", "Redline signs in through each vendor's own CLI and never stores your credentials.");
        for id in ProviderId::ALL {
            provider_row(ui, v, id);
            if id != ProviderId::Antigravity {
                ui.separator();
            }
        }
    });
    ui.add_space(14.0);

    card(ui, t, |ui| {
        card_title(ui, t, "Integrations", "Stream Deck, OBS, status bars, scripts and AI agents");
        let desc = "Serve your usage at http://127.0.0.1 for other apps. Read-only, this computer only, no e-mails or tokens.";
        row(ui, t, "Local API", desc, |ui| {
            if widgets::toggle(ui, t, &mut v.cfg.api_enabled).changed() {
                v.config_changed = true;
            }
        });
        row(ui, t, "Port", "Change it if another app already uses this port.", |ui| {
            let r = ui.add(egui::DragValue::new(&mut v.cfg.api_port).range(1024..=65535).speed(1));
            if r.drag_stopped() || r.lost_focus() {
                v.config_changed = true;
            }
        });
        match (v.api_running, &v.api_error) {
            (Some(port), _) => {
                let base = format!("http://127.0.0.1:{port}");
                ui.horizontal_wrapped(|ui| {
                    widgets::pill(ui, "RUNNING", t.ok, alpha(t.ok, 0.14));
                    ui.label(RichText::new(&base).monospace().color(t.text));
                    if widgets::button(ui, t, "Copy URL", widgets::Kind::Ghost).clicked() {
                        ui.ctx().copy_text(base.clone());
                        v.act(Action::Toast("API address copied".into()));
                    }
                    if widgets::button(ui, t, "Try it", widgets::Kind::Ghost).clicked() {
                        v.act(Action::Open(format!("{base}/v1/usage")));
                    }
                    if widgets::button(ui, t, "OBS overlay", widgets::Kind::Ghost).clicked() {
                        v.act(Action::Open(format!("{base}/v1/overlay")));
                    }
                });
            }
            (None, Some(e)) if v.cfg.api_enabled => {
                ui.label(RichText::new(format!("Not running: {e}. Pick another port.")).color(t.warn));
            }
            _ => {}
        }
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            if widgets::button(ui, t, "Stream Deck plugin", widgets::Kind::Ghost).clicked() {
                v.act(Action::Open(format!("{}/tree/main/integrations/streamdeck", crate::REPO_URL)));
            }
            if widgets::button(ui, t, "API docs", widgets::Kind::Ghost).clicked() {
                v.act(Action::Open(format!("{}/blob/main/docs/API.md", crate::REPO_URL)));
            }
            if widgets::button(ui, t, "Use with AI agents (MCP)", widgets::Kind::Ghost).clicked() {
                v.act(Action::Open(format!("{}/blob/main/docs/MCP.md", crate::REPO_URL)));
            }
        });
    });
    ui.add_space(14.0);

    card(ui, t, |ui| {
        card_title(ui, t, "About", "");
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(vec2(36.0, 36.0), Sense::hover());
            widgets::logo(ui.painter(), rect, t);
            ui.vertical(|ui| {
                ui.label(RichText::new(format!("Redline {}", crate::VERSION)).font(theme::semibold(15.0)).color(t.text));
                ui.label(RichText::new("Open source · MIT · no telemetry · no accounts").color(t.text_dim));
            });
        });
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if widgets::button(ui, t, "GitHub", widgets::Kind::Ghost).clicked() {
                v.act(Action::Open(crate::REPO_URL.into()));
            }
            if widgets::button(ui, t, "Discord", widgets::Kind::Ghost).clicked() {
                v.act(Action::Open(DISCORD_URL.into()));
            }
            if widgets::button(ui, t, "Report a bug", widgets::Kind::Ghost).clicked() {
                v.act(Action::Open(format!("{}/issues/new/choose", crate::REPO_URL)));
            }
            if let Some(dir) = Config::dir()
                && widgets::button(ui, t, "Open config folder", widgets::Kind::Ghost).clicked()
            {
                let _ = std::fs::create_dir_all(&dir);
                v.act(Action::Open(dir.display().to_string()));
            }
        });
        ui.add_space(4.0);
        ui.label(
            RichText::new("Keyboard: Ctrl+R refresh · Ctrl+M mini mode · Ctrl+T next theme · Ctrl+1-6 pages")
                .font(theme::regular(12.0))
                .color(t.text_faint),
        );
    });
}

fn row(ui: &mut Ui, t: &Palette, title: &str, sub: &str, add: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(RichText::new(title).font(theme::semibold(13.5)).color(t.text));
            ui.label(RichText::new(sub).font(theme::regular(12.0)).color(t.text_faint));
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), add);
    });
    ui.add_space(6.0);
}

fn theme_gallery(ui: &mut Ui, t: &Palette, v: &mut View<'_>) {
    let w = 150.0;
    let h = 96.0;
    let gap = 12.0;
    let per_row = (((ui.available_width() + gap) / (w + gap)).floor() as usize).max(1);
    for chunk in theme::all().chunks(per_row) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for &p in chunk {
                let (rect, resp) = ui.allocate_exact_size(vec2(w, h + 22.0), Sense::click());
                let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
                let sel = v.cfg.theme == p.id;
                theme_preview(ui, Rect::from_min_size(rect.min, vec2(w, h)), p);
                let ring = if sel {
                    Stroke::new(2.0, t.accent)
                } else if resp.hovered() {
                    Stroke::new(1.5, alpha(t.text, 0.4))
                } else {
                    Stroke::new(1.0, t.border)
                };
                ui.painter().rect_stroke(Rect::from_min_size(rect.min, vec2(w, h)), CornerRadius::same(10), ring, StrokeKind::Outside);
                ui.painter().text(
                    pos2(rect.left() + 2.0, rect.top() + h + 6.0),
                    egui::Align2::LEFT_TOP,
                    p.name,
                    theme::semibold(12.0),
                    if sel { t.text } else { t.text_dim },
                );
                if resp.clicked() && !sel {
                    v.cfg.theme = p.id.to_string();
                    v.config_changed = true;
                }
            }
        });
        ui.add_space(6.0);
    }
}

/// A miniature of the app painted in the theme's colours.
fn theme_preview(ui: &Ui, r: Rect, p: &Palette) {
    let painter = ui.painter_at(r);
    painter.rect_filled(r, CornerRadius::same(10), p.bg);
    let side = Rect::from_min_max(r.min, pos2(r.left() + 30.0, r.bottom()));
    painter.rect_filled(side, CornerRadius { nw: 10, sw: 10, ne: 0, se: 0 }, p.sidebar);
    for i in 0..4 {
        let y = r.top() + 14.0 + i as f32 * 11.0;
        let c = if i == 0 { p.accent } else { p.text_faint };
        painter.rect_filled(Rect::from_min_size(pos2(side.left() + 8.0, y), vec2(14.0, 4.0)), CornerRadius::same(2), c);
    }
    let card = Rect::from_min_max(pos2(side.right() + 8.0, r.top() + 10.0), pos2(r.right() - 8.0, r.bottom() - 10.0));
    painter.rect(card, CornerRadius::same(6), p.surface, Stroke::new(1.0, p.border), StrokeKind::Inside);
    let c = pos2(card.left() + 26.0, card.center().y + 2.0);
    widgets::arc(&painter, c, 15.0, std::f32::consts::PI * 0.75, std::f32::consts::PI * 2.25, 4.0, p.surface2, true);
    widgets::arc(&painter, c, 15.0, std::f32::consts::PI * 0.75, std::f32::consts::PI * 1.8, 4.0, p.accent, true);
    for (i, col) in [p.claude, p.codex, p.antigravity].into_iter().enumerate() {
        let y = card.top() + 14.0 + i as f32 * 13.0;
        painter.circle_filled(pos2(card.left() + 54.0, y + 2.0), 3.0, col);
        let len = [38.0, 26.0, 32.0][i];
        painter.rect_filled(Rect::from_min_size(pos2(card.left() + 62.0, y), vec2(len, 4.0)), CornerRadius::same(2), p.text_dim);
    }
}

fn provider_row(ui: &mut Ui, v: &mut View<'_>, id: ProviderId) {
    let t = v.t;
    let snap = v.snap(id).clone();
    ui.horizontal(|ui| {
        widgets::dot(ui, t.provider(id), 5.0);
        ui.label(RichText::new(id.name()).font(theme::semibold(14.0)).color(t.text));
        let sc = super::status_color(t, &snap);
        widgets::pill(ui, super::status_text(&snap.status), sc, alpha(sc, 0.14));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let mut enabled = v.cfg.provider(id).enabled;
            if widgets::toggle(ui, t, &mut enabled).changed() {
                v.cfg.provider_mut(id).enabled = enabled;
                v.config_changed = true;
                v.act(Action::Refresh(Some(id)));
            }
            let label = match snap.status {
                Status::Ok => "Switch account",
                Status::NotInstalled => "Install",
                _ => "Sign in",
            };
            if widgets::button(ui, t, label, widgets::Kind::Ghost).clicked() {
                v.act(Action::SignIn(id));
            }
        });
    });
    let found = super::cli_display(v, id);
    ui.horizontal(|ui| {
        ui.label(RichText::new("Detected").font(theme::regular(12.0)).color(t.text_faint));
        ui.add_space(8.0);
        match found {
            Some(p) => ui.label(RichText::new(p).monospace().color(t.text_dim)),
            None => ui.label(RichText::new(format!("`{}` not found on PATH", providers::meta(id).cli)).color(t.warn)),
        };
    });
    ui.horizontal(|ui| {
        ui.label(RichText::new("Custom path").font(theme::regular(12.0)).color(t.text_faint));
        let r = ui.add(
            egui::TextEdit::singleline(&mut v.cfg.provider_mut(id).cli_path)
                .hint_text("auto-detect")
                .desired_width(ui.available_width().min(420.0)),
        );
        if r.lost_focus() {
            v.config_changed = true;
            v.act(Action::Refresh(Some(id)));
        }
    });
}
