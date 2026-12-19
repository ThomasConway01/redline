//! History: long-range token activity from local logs.

use egui::{RichText, Ui};

use super::{Action, View, card, card_title, page_header, responsive_columns, stat, widgets};
use crate::format;
use crate::model::ProviderId;
use crate::theme;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Range {
    Week,
    Month,
    Quarter,
    Year,
}

impl Range {
    fn days(self) -> u32 {
        match self {
            Range::Week => 7,
            Range::Month => 30,
            Range::Quarter => 90,
            Range::Year => 365,
        }
    }
}

pub fn show(ui: &mut Ui, v: &mut View<'_>, range: &mut Range) {
    let t = v.t;
    page_header(ui, t, "History", "Token activity from the logs your CLIs keep on this computer. Nothing leaves your machine.");

    ui.horizontal(|ui| {
        widgets::segmented(ui, t, range, &[(Range::Week, "7D"), (Range::Month, "30D"), (Range::Quarter, "90D"), (Range::Year, "1Y")]);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if widgets::button(ui, t, "Rescan", widgets::Kind::Ghost).clicked() {
                v.act(Action::Rescan);
            }
            if let Some(at) = v.history.generated_at {
                ui.label(
                    RichText::new(format!("{} files · scanned {} · {} ms", v.history.files, format::ago(at), v.history.scan_ms))
                        .font(theme::regular(12.0))
                        .color(t.text_faint),
                );
            }
        });
    });
    ui.add_space(12.0);

    if !v.history_ready {
        card(ui, t, |ui| super::overview::scanning(ui, t));
        return;
    }

    let h = v.history;
    let days = range.days();
    let s = h.summary(Some(days), None);

    responsive_columns(ui, 210.0, 4, |ui, i| match i {
        0 => stat(ui, t, "Tokens", &format::tokens(s.total_tokens()), &format!("{} days", days), t.accent),
        1 => stat(ui, t, "Requests", &format::thousands(s.total_requests() as u64), "model responses", t.claude),
        2 => stat(ui, t, "API value", &format::usd(s.total_cost()), "Claude at API prices", t.ok),
        _ => stat(ui, t, "Active days", &format!("{} / {}", s.active_days, days), "days with activity", t.warn),
    });
    ui.add_space(14.0);

    card(ui, t, |ui| {
        card_title(ui, t, "Daily tokens", &format!("last {days} days"));
        widgets::daily_chart(ui, t, &h.series(days, None), 220.0);
    });
    ui.add_space(14.0);

    responsive_columns(ui, 420.0, 2, |ui, i| {
        if i == 0 {
            card(ui, t, |ui| {
                card_title(ui, t, "Token mix", "where the tokens go");
                let mut total = crate::model::Tokens::default();
                for p in ProviderId::ALL {
                    total.add(&s.tokens[p.index()]);
                }
                let all = total.total().max(1) as f32;
                for (label, n, col) in [
                    ("Cache reads", total.cache_read, t.accent),
                    ("Cache writes", total.cache_write, t.warn),
                    ("Fresh input", total.input, t.claude),
                    ("Output", total.output, t.ok),
                ] {
                    ui.horizontal(|ui| {
                        widgets::dot(ui, col, 4.0);
                        ui.label(RichText::new(label).font(theme::semibold(12.5)).color(t.text));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(RichText::new(format::pct(n as f32 / all * 100.0)).font(theme::regular(12.0)).color(t.text_faint));
                            ui.label(RichText::new(format::tokens(n)).font(theme::semibold(12.5)).color(t.text_dim));
                        });
                    });
                    let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 5.0), egui::Sense::hover());
                    widgets::bar(ui.painter(), rect, n as f32 / all * 100.0, col, t.surface2);
                    ui.add_space(4.0);
                }
                ui.add_space(4.0);
                ui.label(
                    RichText::new("Cache reads are cheap re-reads of context. They are usually the bulk of agent traffic.")
                        .font(theme::regular(12.0))
                        .color(t.text_faint),
                );
            });
        } else {
            card(ui, t, |ui| {
                card_title(ui, t, "By provider", "");
                for p in ProviderId::ALL {
                    let tok = s.tokens[p.index()].total();
                    if tok == 0 && !h.has_source[p.index()] {
                        continue;
                    }
                    ui.horizontal(|ui| {
                        widgets::dot(ui, t.provider(p), 5.0);
                        ui.label(RichText::new(p.name()).font(theme::semibold(13.5)).color(t.text));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if s.cost[p.index()] > 0.0 {
                                ui.label(RichText::new(format::usd(s.cost[p.index()])).font(theme::regular(12.0)).color(t.text_faint));
                            }
                            ui.label(RichText::new(format::tokens(tok)).font(theme::semibold(13.0)).color(t.text_dim));
                        });
                    });
                    let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 6.0), egui::Sense::hover());
                    widgets::bar(ui.painter(), rect, tok as f32 / s.total_tokens().max(1) as f32 * 100.0, t.provider(p), t.surface2);
                    ui.add_space(6.0);
                }
            });
        }
    });
    ui.add_space(14.0);

    card(ui, t, |ui| {
        card_title(ui, t, "Models", &format!("last {days} days"));
        if s.models.is_empty() {
            ui.label(RichText::new("No activity in this range.").color(t.text_dim));
            return;
        }
        egui::Grid::new("models").num_columns(5).spacing([24.0, 10.0]).striped(false).show(ui, |ui| {
            for h in ["MODEL", "REQUESTS", "TOKENS", "CACHE HIT", "API VALUE"] {
                ui.label(RichText::new(h).font(theme::semibold(10.5)).color(t.text_faint));
            }
            ui.end_row();
            for (p, model, agg) in s.models.iter().take(14) {
                ui.horizontal(|ui| {
                    widgets::dot(ui, t.provider(*p), 4.0);
                    ui.label(RichText::new(model).font(theme::semibold(13.0)).color(t.text));
                });
                ui.label(RichText::new(format::thousands(agg.requests as u64)).color(t.text_dim));
                ui.label(RichText::new(format::tokens(agg.tokens.total())).color(t.text));
                let prompt = agg.tokens.input + agg.tokens.cache_read + agg.tokens.cache_write;
                let hit = if prompt > 0 { agg.tokens.cache_read as f32 / prompt as f32 * 100.0 } else { 0.0 };
                ui.label(RichText::new(format::pct(hit)).color(t.text_dim));
                ui.label(RichText::new(if agg.cost > 0.0 { format::usd(agg.cost) } else { "—".into() }).color(t.text_dim));
                ui.end_row();
            }
        });
    });
    ui.add_space(14.0);

    card(ui, t, |ui| {
        card_title(ui, t, "Year in tokens", "every day you shipped with an AI agent");
        widgets::heatmap(ui, t, h, 53, t.accent, None);
    });
}
