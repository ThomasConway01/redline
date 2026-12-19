//! Mini mode: a tiny always-on-top HUD with one ring per provider.

use egui::{Align2, CornerRadius, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};

use super::{Action, View, widgets};
use crate::format;
use crate::model::ProviderId;
use crate::theme;

pub const SIZE: egui::Vec2 = egui::vec2(420.0, 132.0);

pub fn show(ui: &mut Ui, v: &mut View<'_>) {
    let t = v.t;
    let full = ui.max_rect();
    let resp = ui.interact(full, ui.scope_id().with("mini-drag"), Sense::click_and_drag());
    if resp.drag_started() {
        ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
    }
    if resp.double_clicked() {
        v.act(Action::ToggleMini);
    }
    let p = ui.painter();
    p.rect(full, CornerRadius::ZERO, t.surface, Stroke::new(1.0, t.border), StrokeKind::Inside);

    let ids: Vec<ProviderId> = ProviderId::ALL.into_iter().filter(|p| v.cfg.provider(*p).enabled).collect();
    let n = ids.len().max(1) as f32;
    let col_w = (full.width() - 44.0) / n;
    for (i, id) in ids.iter().enumerate() {
        let s = v.snap(*id);
        let head = s.headline().filter(|_| s.status.is_ok());
        let c = pos2(full.left() + 14.0 + col_w * (i as f32 + 0.5), full.top() + 50.0);
        let base = t.provider(*id);
        let col = head.map(|l| t.level(l.used_pct, base, v.cfg.warn_at, v.cfg.critical_at)).unwrap_or(t.text_faint);
        widgets::ring(p, t, c, 30.0, 6.0, head.map(|l| l.used_pct), col);
        let txt = head.map(|l| format::pct(l.used_pct)).unwrap_or_else(|| "—".into());
        p.text(c, Align2::CENTER_CENTER, txt, theme::heavy(17.0), t.text);
        p.text(c + vec2(0.0, 46.0), Align2::CENTER_CENTER, id.name(), theme::semibold(12.0), t.text);
        let sub = match head {
            Some(l) => match l.resets_at {
                Some(r) => format!("{} · {}", l.label, format::until(r)),
                None => l.label.clone(),
            },
            None => super::status_text(&s.status).to_string(),
        };
        p.text(c + vec2(0.0, 62.0), Align2::CENTER_CENTER, sub, theme::regular(10.5), t.text_faint);
    }

    // Expand button in the corner.
    let b = Rect::from_min_size(pos2(full.right() - 32.0, full.top() + 6.0), vec2(26.0, 26.0));
    let br = ui.interact(b, ui.scope_id().with("mini-expand"), Sense::click()).on_hover_text("Back to full window (double-click anywhere)");
    if br.hovered() {
        ui.painter().rect_filled(b, CornerRadius::same(6), t.hover());
    }
    widgets::paint_icon(ui.painter(), b.shrink(7.0), widgets::Icon::Expand, if br.hovered() { t.text } else { t.text_dim });
    if br.clicked() {
        v.act(Action::ToggleMini);
    }
}
