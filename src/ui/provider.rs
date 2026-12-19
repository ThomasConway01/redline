//! Provider detail page: every limit, account details, and local activity.

use egui::{RichText, Ui};

use super::{Action, View, card, card_title, responsive_columns, status_blurb, status_color, status_text, widgets};
use crate::format;
use crate::model::{ProviderId, Status};
use crate::providers;
use crate::theme::{self, alpha};
use widgets::{GaugeArgs, Kind};

pub fn show(ui: &mut Ui, v: &mut View<'_>, id: ProviderId, confirm_sign_out: &mut Option<(ProviderId, f64)>) {
    let t = v.t;
    let snap = v.snap(id).clone();
    let color = t.provider(id);
    let meta = providers::meta(id);

    // Header.
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                widgets::dot(ui, color, 7.0);
                ui.label(RichText::new(id.name()).font(theme::heavy(28.0)).color(t.text));
                if let Some(plan) = &snap.account.plan {
                    widgets::pill(ui, plan, color, alpha(color, 0.14));
                }
                let sc = status_color(t, &snap);
                let st = if snap.offline { "Offline" } else { status_text(&snap.status) };
                widgets::pill(ui, st, sc, alpha(sc, 0.14));
            });
            let mut who = Vec::new();
            if let Some(e) = &snap.account.email {
                who.push(v.email(e));
            }
            if let Some(o) = &snap.account.organization
                && !v.cfg.privacy
            {
                who.push(o.clone());
            }
            who.push(format!("by {}", id.vendor()));
            ui.label(RichText::new(who.join("  ·  ")).font(theme::regular(14.0)).color(t.text_dim));
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if widgets::icon_button(ui, t, widgets::Icon::External, "Open the web usage page").clicked() {
                v.act(Action::Open(meta.web_usage_url.into()));
            }
            if v.busy[id.index()] {
                ui.add(egui::Spinner::new().size(16.0).color(t.text_faint));
            } else if widgets::icon_button(ui, t, widgets::Icon::Refresh, "Refresh now").clicked() {
                v.act(Action::Refresh(Some(id)));
            }
            let now = ui.input(|i| i.time);
            match snap.status {
                Status::Ok | Status::Expired | Status::Error(_) => {
                    let confirming = confirm_sign_out.is_some_and(|(p, at)| p == id && now - at < 4.0);
                    if confirming {
                        if widgets::button(ui, t, "Confirm sign out", Kind::Danger).clicked() {
                            *confirm_sign_out = None;
                            v.act(Action::SignOut(id));
                        }
                        ui.ctx().request_repaint_after(std::time::Duration::from_millis(500));
                    } else if snap.status.is_ok() && widgets::button(ui, t, "Sign out", Kind::Ghost).clicked() {
                        *confirm_sign_out = Some((id, now));
                    }
                    let label = if snap.status.is_ok() { "Switch account" } else { "Sign in again" };
                    if widgets::button(ui, t, label, if snap.status.is_ok() { Kind::Ghost } else { Kind::Primary }).clicked() {
                        v.act(Action::SignIn(id));
                    }
                }
                Status::SignedOut => {
                    if widgets::button(ui, t, &format!("Sign in to {}", id.name()), Kind::Primary).clicked() {
                        v.act(Action::SignIn(id));
                    }
                }
                Status::NotInstalled => {
                    if widgets::button(ui, t, meta.install_hint, Kind::Primary).clicked() {
                        v.act(Action::Open(meta.install_url.into()));
                    }
                }
                Status::Loading => {}
            }
        });
    });
    ui.add_space(16.0);

    if !v.cfg.provider(id).enabled {
        card(ui, t, |ui| {
            ui.label(RichText::new(format!("{} is turned off in Settings.", id.name())).color(t.text_dim));
        });
        return;
    }

    if !snap.status.is_ok() {
        card(ui, t, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(18.0);
                ui.label(RichText::new(status_text(&snap.status)).font(theme::heavy(20.0)).color(t.text));
                ui.label(RichText::new(status_blurb(&snap)).color(t.text_dim));
                ui.add_space(10.0);
                super::provider_cta(ui, v, id);
                ui.add_space(14.0);
            });
        });
        ui.add_space(14.0);
    } else {
        // One gauge per limit.
        let limits = snap.limits.clone();
        responsive_columns(ui, 230.0, limits.len(), |ui, i| {
            let l = &limits[i];
            card(ui, t, |ui| {
                ui.vertical_centered(|ui| {
                    let sub = l.resets_at.map(|r| format!("resets in {}", format::until(r))).unwrap_or_else(|| "no reset reported".into());
                    widgets::gauge(
                        ui,
                        t,
                        GaugeArgs {
                            id: ui.scope_id().with(("limit", &l.id)),
                            diameter: 170.0,
                            pct: Some(l.used_pct),
                            color,
                            warn_at: v.cfg.warn_at,
                            critical_at: v.cfg.critical_at,
                            caption: &l.full_label(),
                            sub: &sub,
                        },
                    );
                    let mut info = format!("{} left", format::pct(l.remaining_pct()));
                    if let Some(w) = l.window {
                        info.push_str(&format!("  ·  {} window", format::window_name(w.num_minutes()).to_lowercase()));
                    }
                    if let Some(r) = l.resets_at {
                        info.push_str(&format!("  ·  {}", format::reset_clock(r)));
                    }
                    ui.label(RichText::new(info).font(theme::regular(12.0)).color(t.text_faint));
                });
            });
        });
        ui.add_space(14.0);
    }

    // Details + breakdown.
    let has_breakdown = !snap.breakdown.is_empty();
    let cols = if has_breakdown { 2 } else { 1 };
    responsive_columns(ui, 380.0, cols, |ui, i| {
        if i == 0 {
            card(ui, t, |ui| {
                card_title(ui, t, "Details", "");
                let path = super::cli_display(v, id).unwrap_or_else(|| "not found".into());
                let mut rows: Vec<(String, String)> = vec![
                    ("Source".into(), if snap.source.is_empty() { "—".into() } else { snap.source.clone() }),
                    ("Updated".into(), format::ago(snap.fetched_at)),
                    ("CLI".into(), path),
                ];
                rows.extend(snap.notes.iter().cloned());
                if let Some(e) = &v.errors[id.index()] {
                    rows.push(("Last error".into(), e.clone()));
                }
                egui::Grid::new(("details", id)).num_columns(2).spacing([18.0, 8.0]).show(ui, |ui| {
                    for (k, val) in rows {
                        ui.label(RichText::new(k).font(theme::semibold(12.5)).color(t.text_faint));
                        ui.add(egui::Label::new(RichText::new(val).font(theme::regular(13.0)).color(t.text)).wrap());
                        ui.end_row();
                    }
                });
            });
        } else {
            card(ui, t, |ui| {
                card_title(ui, t, "Where your week went", "share of weekly usage");
                for (label, pct) in &snap.breakdown {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(label).font(theme::semibold(12.5)).color(t.text));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(RichText::new(format::pct(*pct)).font(theme::semibold(12.5)).color(t.text_dim));
                        });
                    });
                    let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 6.0), egui::Sense::hover());
                    widgets::bar(ui.painter(), rect, *pct, color, t.surface2);
                    ui.add_space(4.0);
                }
            });
        }
    });
    ui.add_space(14.0);

    // Local activity.
    if id != ProviderId::Antigravity {
        let h = v.history;
        let month = h.summary(Some(30), Some(id));
        card(ui, t, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Local activity").font(theme::semibold(15.0)).color(t.text));
                ui.label(RichText::new("last 30 days · from this computer's logs").font(theme::regular(12.5)).color(t.text_faint));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if month.cost[id.index()] > 0.0 {
                        ui.label(
                            RichText::new(format!("{} API value", format::usd(month.cost[id.index()])))
                                .font(theme::semibold(12.5))
                                .color(t.text_dim),
                        );
                    }
                    ui.label(
                        RichText::new(format!("{} tokens  ·  ", format::tokens(month.total_tokens())))
                            .font(theme::semibold(12.5))
                            .color(t.text_dim),
                    );
                });
            });
            ui.add_space(8.0);
            if v.history_ready {
                widgets::daily_chart(ui, t, &h.series(30, Some(id)), 170.0);
                ui.add_space(10.0);
                super::overview::top_models(ui, t, &month, 6);
            } else {
                super::overview::scanning(ui, t);
            }
        });
    } else {
        card(ui, t, |ui| {
            ui.label(
                RichText::new("Antigravity keeps its history in a private database, so Redline shows live quota only. Local history is on the roadmap.")
                    .color(t.text_dim),
            );
        });
    }
}
