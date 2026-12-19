//! Overview: every provider at a glance, plus your recent activity.

use chrono::{Local, Timelike};
use egui::{RichText, Ui};

use super::{View, card, card_title, page_header, provider_card, responsive_columns, stat, widgets};
use crate::format;
use crate::model::{ProviderId, Status};
use crate::theme;

fn greeting() -> &'static str {
    match Local::now().hour() {
        5..=11 => "Good morning",
        12..=17 => "Good afternoon",
        _ => "Good evening",
    }
}

/// One sentence that tells you how close you are to the redline.
pub fn summary_line(v: &View<'_>) -> String {
    let mut best: Option<(ProviderId, String, f32, Option<chrono::DateTime<chrono::Utc>>)> = None;
    for s in v.snaps.iter() {
        if !s.status.is_ok() || !v.cfg.provider(s.provider).enabled {
            continue;
        }
        if let Some(l) = s.headline()
            && best.as_ref().is_none_or(|b| l.used_pct > b.2)
        {
            best = Some((s.provider, l.full_label(), l.used_pct, l.resets_at));
        }
    }
    let Some((p, label, pct, reset)) = best else {
        let any_loading = v.snaps.iter().any(|s| s.status == Status::Loading);
        return if any_loading { "Reading your limits…".into() } else { "Connect a provider to start tracking your limits.".into() };
    };
    let reset = reset.map(|r| format!(", resets in {}", format::until(r))).unwrap_or_default();
    if pct >= v.cfg.critical_at {
        format!("{} · {} is in the red at {}{reset}.", p.name(), label, format::pct(pct))
    } else if pct >= v.cfg.warn_at {
        format!("Heads up: {} · {} is at {}{reset}.", p.name(), label, format::pct(pct))
    } else {
        format!("All clear. Closest to a limit: {} · {} at {}.", p.name(), label, format::pct(pct))
    }
}

pub fn show(ui: &mut Ui, v: &mut View<'_>) {
    let t = v.t;
    let sub = summary_line(v);
    page_header(ui, t, greeting(), &sub);

    let ids: Vec<ProviderId> = ProviderId::ALL.into_iter().filter(|p| v.cfg.provider(*p).enabled).collect();
    if ids.is_empty() {
        card(ui, t, |ui| {
            ui.label(RichText::new("All providers are turned off. Enable one in Settings.").color(t.text_dim));
        });
    }
    responsive_columns(ui, 300.0, ids.len(), |ui, i| provider_card(ui, v, ids[i]));
    ui.add_space(14.0);

    let h = v.history;
    let today = h.summary(Some(1), None);
    let yesterday_total = {
        let y = h.summary(Some(2), None);
        y.total_tokens().saturating_sub(today.total_tokens())
    };
    let week = h.summary(Some(7), None);
    let month = h.summary(Some(30), None);
    let ready = v.history_ready;
    let streak = h.streak();

    responsive_columns(ui, 210.0, 4, |ui, i| {
        let dash = || "—".to_string();
        match i {
            0 => {
                let delta = if today.total_tokens() == 0 {
                    "nothing yet today".to_string()
                } else if yesterday_total > 0 {
                    let d = (today.total_tokens() as f64 / yesterday_total as f64 - 1.0) * 100.0;
                    format!("{}{:.0}% vs yesterday", if d >= 0.0 { "+" } else { "" }, d)
                } else {
                    format!("{} requests", format::thousands(today.total_requests() as u64))
                };
                stat(ui, t, "Tokens today", &if ready { format::tokens(today.total_tokens()) } else { dash() }, &delta, t.accent)
            }
            1 => stat(
                ui,
                t,
                "Last 7 days",
                &if ready { format::tokens(week.total_tokens()) } else { dash() },
                &format!("{} active days", week.active_days),
                t.claude,
            ),
            2 => {
                stat(ui, t, "API value · 30d", &if ready { format::usd(month.total_cost()) } else { dash() }, "Claude at API prices", t.ok)
            }
            _ => stat(ui, t, "Streak", &format!("{streak} {}", if streak == 1 { "day" } else { "days" }), "of consecutive coding", t.warn),
        }
    });
    ui.add_space(14.0);

    card(ui, t, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Activity").font(theme::semibold(15.0)).color(t.text));
            ui.label(RichText::new("tokens per day · last 30 days").font(theme::regular(12.5)).color(t.text_faint));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                for p in ProviderId::ALL.iter().rev() {
                    if h.has_source[p.index()] || v.demo {
                        ui.label(RichText::new(p.name()).font(theme::regular(12.0)).color(t.text_dim));
                        widgets::dot(ui, t.provider(*p), 4.0);
                        ui.add_space(6.0);
                    }
                }
            });
        });
        ui.add_space(8.0);
        if ready {
            widgets::daily_chart(ui, t, &h.series(30, None), 190.0);
        } else {
            scanning(ui, t);
        }
    });
    ui.add_space(14.0);

    responsive_columns(ui, 440.0, 2, |ui, i| {
        if i == 0 {
            card(ui, t, |ui| {
                card_title(ui, t, "Heatmap", "last 6 months");
                if ready {
                    widgets::heatmap(ui, t, h, 26, t.accent, None);
                } else {
                    scanning(ui, t);
                }
            });
        } else {
            card(ui, t, |ui| {
                card_title(ui, t, "Top models", "last 30 days");
                top_models(ui, v.t, &month, 5);
            });
        }
    });
}

pub fn scanning(ui: &mut Ui, t: &crate::theme::Palette) {
    ui.horizontal(|ui| {
        ui.add(egui::Spinner::new().size(14.0).color(t.text_faint));
        ui.label(RichText::new("Scanning local logs…").color(t.text_dim));
    });
}

pub fn top_models(ui: &mut Ui, t: &crate::theme::Palette, s: &crate::history::RangeSummary, n: usize) {
    if s.models.is_empty() {
        ui.label(RichText::new("No local activity yet.").color(t.text_dim));
        return;
    }
    let max = s.models.first().map(|m| m.2.tokens.total()).unwrap_or(1).max(1);
    for (p, model, agg) in s.models.iter().take(n) {
        ui.horizontal(|ui| {
            widgets::dot(ui, t.provider(*p), 4.0);
            ui.label(RichText::new(model).font(theme::semibold(12.5)).color(t.text));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if agg.cost > 0.0 {
                    ui.label(RichText::new(format::usd(agg.cost)).font(theme::regular(12.0)).color(t.text_faint));
                }
                ui.label(RichText::new(format::tokens(agg.tokens.total())).font(theme::semibold(12.5)).color(t.text_dim));
            });
        });
        let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 4.0), egui::Sense::hover());
        widgets::bar(ui.painter(), rect, agg.tokens.total() as f32 / max as f32 * 100.0, t.provider(*p), t.surface2);
        ui.add_space(5.0);
    }
}
