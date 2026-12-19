//! Hand-painted widgets: the rev-counter gauge, rings, bars, charts, heatmap
//! and icons. Everything is vector-drawn, so it stays crisp at any scale.

use std::f32::consts::{PI, TAU};

use chrono::{Datelike, NaiveDate};
use egui::epaint::PathShape;
use egui::text::LayoutJob;
use egui::{
    Align2, Color32, CornerRadius, Id, Painter, Pos2, Rect, Response, RichText, Sense, Stroke, StrokeKind, TextFormat, Ui, pos2, vec2,
};

use crate::format;
use crate::history::Report;
use crate::model::{PROVIDERS, ProviderId};
use crate::theme::{self, Palette, alpha, mix};

/// Gauge sweep: 270°, opening at the bottom like a rev counter.
const START: f32 = PI * 0.75;
const SWEEP: f32 = PI * 1.5;

fn arc_points(c: Pos2, r: f32, a0: f32, a1: f32) -> Vec<Pos2> {
    let n = ((a1 - a0).abs() * r / 2.5).ceil().max(2.0) as usize;
    (0..=n)
        .map(|i| {
            let a = a0 + (a1 - a0) * i as f32 / n as f32;
            c + vec2(a.cos(), a.sin()) * r
        })
        .collect()
}

#[allow(clippy::too_many_arguments)]
pub fn arc(p: &Painter, c: Pos2, r: f32, a0: f32, a1: f32, width: f32, color: Color32, caps: bool) {
    if (a1 - a0).abs() < 1e-4 {
        return;
    }
    let pts = arc_points(c, r, a0, a1);
    let (first, last) = (pts[0], pts[pts.len() - 1]);
    p.add(PathShape::line(pts, Stroke::new(width, color)));
    if caps {
        p.circle_filled(first, width / 2.0, color);
        p.circle_filled(last, width / 2.0, color);
    }
}

pub struct GaugeArgs<'a> {
    pub id: Id,
    pub diameter: f32,
    pub pct: Option<f32>,
    pub color: Color32,
    pub warn_at: f32,
    pub critical_at: f32,
    pub caption: &'a str,
    pub sub: &'a str,
}

/// The signature Redline gauge: a 270° rev counter with a red zone.
pub fn gauge(ui: &mut Ui, t: &Palette, a: GaugeArgs<'_>) -> Response {
    let d = a.diameter;
    let (rect, resp) = ui.allocate_exact_size(vec2(d, d * 0.86 + 4.0), Sense::hover());
    let p = ui.painter_at(rect.expand(12.0));
    let minimal = t.minimal();
    let th = if minimal { (d * 0.042).clamp(3.0, 9.0) } else { (d * 0.068).clamp(5.0, 15.0) };
    let r = d / 2.0 - (d * 0.068).clamp(5.0, 15.0) * 1.25;
    let c = pos2(rect.center().x, rect.top() + d / 2.0);

    // Track.
    arc(&p, c, r, START, START + SWEEP, th, t.surface2, true);

    let at = |pct: f32| START + SWEEP * (pct / 100.0).clamp(0.0, 1.0);
    if minimal {
        // Just a hairline where the redline starts.
        let ang = at(a.critical_at);
        let dir = vec2(ang.cos(), ang.sin());
        p.line_segment([c + dir * (r + th), c + dir * (r + th + 5.0)], Stroke::new(1.5, alpha(t.danger, 0.8)));
    } else {
        // Red zone on the outside, just like a tachometer.
        let zr = r + th * 0.5 + 4.0;
        arc(&p, c, zr, at(a.warn_at), at(a.critical_at), 2.0, alpha(t.warn, 0.75), false);
        arc(&p, c, zr, at(a.critical_at), at(100.0), 2.5, t.danger, false);
    }

    // Ticks.
    for i in (0..=20).filter(|_| !minimal) {
        let f = i as f32 * 5.0;
        let ang = at(f);
        let major = i % 2 == 0;
        let len = if major { th * 0.75 } else { th * 0.4 };
        let r0 = r - th * 0.5 - 4.0;
        let dir = vec2(ang.cos(), ang.sin());
        let col = if f >= a.critical_at {
            alpha(t.danger, 0.9)
        } else if f >= a.warn_at {
            alpha(t.warn, 0.8)
        } else {
            alpha(t.text_faint, if major { 0.55 } else { 0.3 })
        };
        p.line_segment([c + dir * r0, c + dir * (r0 - len)], Stroke::new(if major { 1.4 } else { 1.0 }, col));
    }

    // Value.
    let shown = a.pct.map(|v| ui.ctx().animate_value_with_time(a.id, v.clamp(0.0, 100.0), 0.9));
    if let Some(v) = shown {
        let col = t.level(v, a.color, a.warn_at, a.critical_at);
        let a1 = at(v);
        if t.dark && v > 0.5 && !minimal {
            arc(&p, c, r, START, a1, th * 2.6, alpha(col, 0.09), false);
            arc(&p, c, r, START, a1, th * 1.6, alpha(col, 0.12), false);
        }
        arc(&p, c, r, START, a1, th, col, true);
        if !minimal {
            let end = c + vec2(a1.cos(), a1.sin()) * r;
            p.circle_filled(end, th * 0.62, col);
            p.circle_filled(end, th * 0.28, t.surface);
        }
    }

    // Read-out.
    let big = d * 0.205;
    let mut job = LayoutJob::default();
    let (num, unit) = match a.pct {
        Some(v) if v > 0.0 && v < 1.0 => ("<1".to_string(), "%"),
        Some(v) => (format!("{:.0}", v.clamp(0.0, 100.0)), "%"),
        None => ("—".to_string(), ""),
    };
    job.append(&num, 0.0, TextFormat { font_id: theme::heavy(big), color: t.text, ..Default::default() });
    job.append(unit, 1.5, TextFormat { font_id: theme::semibold(big * 0.42), color: t.text_dim, ..Default::default() });
    let g = p.layout_job(job);
    p.galley(c - vec2(g.size().x / 2.0, g.size().y * 0.62), g, t.text);

    p.text(c + vec2(0.0, d * 0.13), Align2::CENTER_CENTER, a.caption, theme::semibold((d * 0.062).max(11.0)), t.text_dim);
    if !a.sub.is_empty() {
        p.text(c + vec2(0.0, d * 0.355), Align2::CENTER_CENTER, a.sub, theme::regular((d * 0.056).max(10.5)), t.text_faint);
    }
    resp
}

/// Full-circle progress ring (mini mode).
pub fn ring(p: &Painter, t: &Palette, c: Pos2, r: f32, th: f32, pct: Option<f32>, color: Color32) {
    p.circle_stroke(c, r, Stroke::new(th, t.surface2));
    if let Some(v) = pct {
        let a0 = -PI / 2.0;
        let a1 = a0 + TAU * (v / 100.0).clamp(0.0, 1.0);
        arc(p, c, r, a0, a1, th, color, true);
    }
}

/// Rounded horizontal progress bar.
pub fn bar(p: &Painter, rect: Rect, pct: f32, color: Color32, track: Color32) {
    let rad = CornerRadius::same((rect.height() / 2.0).round() as u8);
    p.rect_filled(rect, rad, track);
    let w = rect.width() * (pct / 100.0).clamp(0.0, 1.0);
    if w > 0.0 {
        let fill = Rect::from_min_size(rect.min, vec2(w.max(rect.height()), rect.height()));
        p.rect_filled(fill, rad, color);
    }
}

/// A small rounded label.
pub fn pill(ui: &mut Ui, text: &str, fg: Color32, bg: Color32) -> Response {
    let font = theme::semibold(11.0);
    let g = ui.painter().layout_no_wrap(text.to_owned(), font, fg);
    let size = g.size() + vec2(16.0, 6.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::same(255), bg);
    ui.painter().galley(rect.center() - g.size() / 2.0, g, fg);
    resp
}

pub fn dot(ui: &mut Ui, color: Color32, r: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(r * 2.0 + 2.0, r * 2.0 + 2.0), Sense::hover());
    ui.painter().circle_filled(rect.center(), r, color);
}

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Primary,
    Ghost,
    Danger,
}

/// Text colour that reads well on top of `bg`.
pub fn on(bg: Color32) -> Color32 {
    let l = 0.2126 * bg.r() as f32 + 0.7152 * bg.g() as f32 + 0.0722 * bg.b() as f32;
    if l > 150.0 { Color32::from_rgb(12, 12, 14) } else { Color32::WHITE }
}

pub fn button(ui: &mut Ui, t: &Palette, text: &str, kind: Kind) -> Response {
    let (fill, fg, stroke) = match kind {
        Kind::Primary => (t.accent, on(t.accent), Stroke::NONE),
        Kind::Ghost => (t.surface2, t.text, Stroke::new(1.0, t.border)),
        Kind::Danger => (alpha(t.danger, 0.14), t.danger, Stroke::new(1.0, alpha(t.danger, 0.5))),
    };
    let b = egui::Button::new(RichText::new(text).font(theme::semibold(13.0)).color(fg))
        .fill(fill)
        .stroke(stroke)
        .corner_radius(CornerRadius::same(8))
        .min_size(vec2(0.0, 30.0));
    ui.add(b).on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Square icon button.
pub fn icon_button(ui: &mut Ui, t: &Palette, icon: Icon, tip: &str) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(30.0, 30.0), Sense::click());
    let hovered = resp.hovered();
    if hovered {
        ui.painter().rect_filled(rect, CornerRadius::same(8), t.hover());
    }
    let col = if hovered { t.text } else { t.text_dim };
    paint_icon(ui.painter(), rect.shrink(8.0), icon, col);
    resp.on_hover_text(tip).on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// iOS-style toggle.
pub fn toggle(ui: &mut Ui, t: &Palette, on_: &mut bool) -> Response {
    let size = vec2(38.0, 22.0);
    let (rect, mut resp) = ui.allocate_exact_size(size, Sense::click());
    if resp.clicked() {
        *on_ = !*on_;
        resp.mark_changed();
    }
    let k = ui.ctx().animate_bool_with_time(resp.id, *on_, 0.15);
    let bg = mix(t.surface2, t.accent, k);
    ui.painter().rect(rect, CornerRadius::same(11), bg, Stroke::new(1.0, mix(t.border, t.accent, k)), StrokeKind::Inside);
    let x = egui::lerp((rect.left() + 11.0)..=(rect.right() - 11.0), k);
    ui.painter().circle_filled(pos2(x, rect.center().y), 8.0, if k > 0.5 { on(t.accent) } else { t.text_dim });
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Segmented control. Returns true when the selection changed.
pub fn segmented<T: PartialEq + Copy>(ui: &mut Ui, t: &Palette, value: &mut T, options: &[(T, &str)]) -> bool {
    let mut changed = false;
    let font = theme::semibold(12.5);
    let pad = vec2(12.0, 6.0);
    let widths: Vec<f32> =
        options.iter().map(|(_, l)| ui.painter().layout_no_wrap((*l).to_owned(), font.clone(), t.text).size().x + pad.x * 2.0).collect();
    let h = 30.0;
    let (rect, _) = ui.allocate_exact_size(vec2(widths.iter().sum::<f32>() + 6.0, h), Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::same(9), t.surface2);
    let mut x = rect.left() + 3.0;
    for ((v, label), w) in options.iter().zip(widths) {
        let r = Rect::from_min_size(pos2(x, rect.top() + 3.0), vec2(w, h - 6.0));
        let resp = ui.interact(r, ui.scope_id().with(label), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        let sel = *value == *v;
        if sel {
            ui.painter().rect(r, CornerRadius::same(7), t.surface, Stroke::new(1.0, t.border), StrokeKind::Inside);
        } else if resp.hovered() {
            ui.painter().rect_filled(r, CornerRadius::same(7), alpha(t.surface, 0.5));
        }
        ui.painter().text(r.center(), Align2::CENTER_CENTER, *label, font.clone(), if sel { t.text } else { t.text_dim });
        if resp.clicked() && !sel {
            *value = *v;
            changed = true;
        }
        x += w;
    }
    changed
}

// ------------------------------------------------------------------- tooltip

pub fn tooltip(ctx: &egui::Context, t: &Palette, at: Pos2, title: &str, rows: &[(Color32, String, String)]) {
    let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Tooltip, Id::unique("redline-tooltip")));
    let title_g = p.layout_no_wrap(title.to_owned(), theme::semibold(12.5), t.text);
    let mut w = title_g.size().x;
    let row_g: Vec<_> = rows
        .iter()
        .map(|(c, l, v)| {
            let lg = p.layout_no_wrap(l.clone(), theme::regular(12.0), t.text_dim);
            let vg = p.layout_no_wrap(v.clone(), theme::semibold(12.0), t.text);
            w = w.max(14.0 + lg.size().x + 18.0 + vg.size().x);
            (*c, lg, vg)
        })
        .collect();
    let h = 10.0 + title_g.size().y + rows.len() as f32 * 19.0 + 8.0;
    let size = vec2(w + 22.0, h);
    let screen = ctx.content_rect();
    let mut pos = at + vec2(14.0, 14.0);
    if pos.x + size.x > screen.right() - 4.0 {
        pos.x = at.x - size.x - 14.0;
    }
    if pos.y + size.y > screen.bottom() - 4.0 {
        pos.y = at.y - size.y - 14.0;
    }
    let rect = Rect::from_min_size(pos, size);
    p.add(
        egui::Shadow { offset: [0, 6], blur: 18, spread: 0, color: Color32::from_black_alpha(90) }.as_shape(rect, CornerRadius::same(10)),
    );
    p.rect(rect, CornerRadius::same(10), t.surface, Stroke::new(1.0, t.border), StrokeKind::Inside);
    let mut y = rect.top() + 9.0;
    p.galley(pos2(rect.left() + 11.0, y), title_g.clone(), t.text);
    y += title_g.size().y + 6.0;
    for (c, lg, vg) in row_g {
        p.circle_filled(pos2(rect.left() + 15.0, y + 7.0), 3.5, c);
        p.galley(pos2(rect.left() + 25.0, y), lg, t.text_dim);
        p.galley(pos2(rect.right() - 11.0 - vg.size().x, y), vg, t.text);
        y += 19.0;
    }
}

// --------------------------------------------------------------------- chart

fn nice_ceil(x: f64) -> f64 {
    if x <= 0.0 {
        return 1.0;
    }
    let e = 10f64.powf(x.log10().floor());
    let f = x / e;
    let n = if f <= 1.0 {
        1.0
    } else if f <= 2.0 {
        2.0
    } else if f <= 2.5 {
        2.5
    } else if f <= 5.0 {
        5.0
    } else {
        10.0
    };
    n * e
}

/// Stacked daily token bars with hover details.
pub fn daily_chart(ui: &mut Ui, t: &Palette, series: &[(NaiveDate, [u64; PROVIDERS], f64)], height: f32) {
    let width = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    let p = ui.painter_at(rect);
    let plot = Rect::from_min_max(rect.min + vec2(46.0, 6.0), rect.max - vec2(4.0, 24.0));
    let n = series.len().max(1);
    let max = series.iter().map(|(_, v, _)| v.iter().sum::<u64>()).max().unwrap_or(0) as f64;
    let top = nice_ceil(max.max(1.0));

    for i in 0..=2 {
        let f = i as f32 / 2.0;
        let y = plot.bottom() - plot.height() * f;
        p.hline(plot.x_range(), y, Stroke::new(1.0, alpha(t.border, if i == 0 { 1.0 } else { 0.6 })));
        let label = format::tokens((top * f as f64) as u64);
        p.text(pos2(plot.left() - 8.0, y), Align2::RIGHT_CENTER, label, theme::regular(10.5), t.text_faint);
    }

    let slot = plot.width() / n as f32;
    let bw = (slot * 0.66).clamp(1.0, 28.0);
    let hover_i = resp
        .hover_pos()
        .filter(|h| plot.expand2(vec2(0.0, 20.0)).contains(*h))
        .map(|h| (((h.x - plot.left()) / slot).floor() as isize).clamp(0, n as isize - 1) as usize);

    let order = [ProviderId::Claude, ProviderId::Codex, ProviderId::Antigravity];
    for (i, (_, vals, _)) in series.iter().enumerate() {
        let cx = plot.left() + slot * (i as f32 + 0.5);
        if hover_i == Some(i) {
            p.rect_filled(
                Rect::from_center_size(pos2(cx, plot.center().y), vec2(slot.max(bw + 6.0), plot.height())),
                CornerRadius::same(4),
                alpha(t.text, 0.05),
            );
        }
        let mut y = plot.bottom();
        let total: u64 = vals.iter().sum();
        if total == 0 {
            p.rect_filled(
                Rect::from_min_max(pos2(cx - bw / 2.0, plot.bottom() - 2.0), pos2(cx + bw / 2.0, plot.bottom())),
                CornerRadius::same(1),
                alpha(t.text_faint, 0.25),
            );
            continue;
        }
        for pid in order {
            let v = vals[pid.index()];
            if v == 0 {
                continue;
            }
            let h = (v as f64 / top) as f32 * plot.height();
            let seg = Rect::from_min_max(pos2(cx - bw / 2.0, y - h), pos2(cx + bw / 2.0, y));
            let dim = hover_i.is_some() && hover_i != Some(i);
            let col = if dim { alpha(t.provider(pid), 0.45) } else { t.provider(pid) };
            p.rect_filled(seg.shrink2(vec2(0.0, 0.75)), CornerRadius::same(if bw > 6.0 { 3 } else { 1 }), col);
            y -= h;
        }
    }

    // X labels.
    let label_idx: Vec<usize> = if n <= 1 { vec![0] } else { vec![0, n / 2, n - 1] };
    for (k, i) in label_idx.into_iter().enumerate() {
        if let Some((d, _, _)) = series.get(i) {
            let x = plot.left() + slot * (i as f32 + 0.5);
            let align = match k {
                0 => Align2::LEFT_TOP,
                2 => Align2::RIGHT_TOP,
                _ => Align2::CENTER_TOP,
            };
            let x = match k {
                0 => x - bw / 2.0,
                2 => x + bw / 2.0,
                _ => x,
            };
            p.text(pos2(x, plot.bottom() + 7.0), align, d.format("%b %-d").to_string(), theme::regular(10.5), t.text_faint);
        }
    }

    if let (Some(i), Some(hp)) = (hover_i, resp.hover_pos()) {
        let (d, vals, cost) = &series[i];
        let mut rows = Vec::new();
        for pid in order {
            if vals[pid.index()] > 0 {
                rows.push((t.provider(pid), pid.name().to_string(), format::tokens(vals[pid.index()])));
            }
        }
        if rows.is_empty() {
            rows.push((t.text_faint, "No activity".into(), String::new()));
        }
        if *cost > 0.0 {
            rows.push((t.accent, "API value".into(), format::usd(*cost)));
        }
        tooltip(ui.ctx(), t, hp, &d.format("%A, %b %-d").to_string(), &rows);
    }
}

/// GitHub-style activity heatmap of daily tokens.
pub fn heatmap(ui: &mut Ui, t: &Palette, report: &Report, max_weeks: usize, color: Color32, filter: Option<ProviderId>) {
    let gap = 3.0;
    let label_w = 28.0;
    let avail = ui.available_width() - label_w;
    // As many weeks as fit (up to max_weeks), then grow the cells to fill the width.
    let weeks = ((avail / (10.0 + gap)).floor() as usize).clamp(4, max_weeks);
    let cell = (avail / weeks as f32 - gap).clamp(10.0, 17.0);
    let today = Report::today();
    let weekday = today.weekday().num_days_from_monday() as i64;
    let start = today - chrono::Duration::days(weekday + (weeks as i64 - 1) * 7);

    let value = |d: NaiveDate| -> u64 {
        report
            .days
            .get(&d)
            .map(|a| match filter {
                Some(p) => a.tokens[p.index()].total(),
                None => a.total_tokens(),
            })
            .unwrap_or(0)
    };
    let mut nonzero: Vec<u64> = (0..weeks as i64 * 7).map(|i| value(start + chrono::Duration::days(i))).filter(|v| *v > 0).collect();
    nonzero.sort_unstable();
    let q = |f: f64| nonzero.get(((nonzero.len() as f64 - 1.0) * f).round() as usize).copied().unwrap_or(0);
    let (q1, q2, q3) = (q(0.25), q(0.5), q(0.75));

    let size = vec2(label_w + weeks as f32 * (cell + gap), 16.0 + 7.0 * (cell + gap));
    let (rect, resp) = ui.allocate_exact_size(size, Sense::hover());
    let p = ui.painter_at(rect);
    let origin = rect.min + vec2(label_w, 16.0);
    for (row, name) in [(0, "Mon"), (2, "Wed"), (4, "Fri")] {
        p.text(
            pos2(rect.left(), origin.y + row as f32 * (cell + gap) + cell / 2.0),
            Align2::LEFT_CENTER,
            name,
            theme::regular(10.0),
            t.text_faint,
        );
    }
    let mut hovered = None;
    let mut last_month = 0;
    let mut last_label_x = f32::NEG_INFINITY;
    for w in 0..weeks {
        let col_start = start + chrono::Duration::days(w as i64 * 7);
        // Label a month at its first full week; skip a partial first column.
        if col_start.month() != last_month {
            last_month = col_start.month();
            let x = origin.x + w as f32 * (cell + gap);
            let partial_first = w == 0 && col_start.day() > 7;
            if !partial_first && w + 2 < weeks && x - last_label_x >= 28.0 {
                p.text(pos2(x, rect.top()), Align2::LEFT_TOP, col_start.format("%b").to_string(), theme::regular(10.0), t.text_faint);
                last_label_x = x;
            }
        }
        for d in 0..7 {
            let date = col_start + chrono::Duration::days(d);
            if date > today {
                continue;
            }
            let v = value(date);
            let lvl = if v == 0 {
                0
            } else if v <= q1 {
                1
            } else if v <= q2 {
                2
            } else if v <= q3 {
                3
            } else {
                4
            };
            let col = match lvl {
                0 => t.surface2,
                1 => mix(t.surface2, color, 0.3),
                2 => mix(t.surface2, color, 0.55),
                3 => mix(t.surface2, color, 0.8),
                _ => color,
            };
            let r = Rect::from_min_size(origin + vec2(w as f32 * (cell + gap), d as f32 * (cell + gap)), vec2(cell, cell));
            p.rect_filled(r, CornerRadius::same(3), col);
            if date == today {
                p.rect_stroke(r.expand(1.0), CornerRadius::same(4), Stroke::new(1.0, alpha(t.text, 0.5)), StrokeKind::Outside);
            }
            if resp.hover_pos().is_some_and(|h| r.expand(gap / 2.0).contains(h)) {
                hovered = Some((date, v));
            }
        }
    }
    if let (Some((date, v)), Some(hp)) = (hovered, resp.hover_pos()) {
        let rows = vec![(color, "Tokens".to_string(), format::tokens(v))];
        tooltip(ui.ctx(), t, hp, &date.format("%a, %b %-d %Y").to_string(), &rows);
    }
}

// --------------------------------------------------------------------- icons

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Icon {
    Overview,
    History,
    Settings,
    Refresh,
    Mini,
    Expand,
    External,
}

pub fn paint_icon(p: &Painter, r: Rect, icon: Icon, col: Color32) {
    let s = Stroke::new(1.6, col);
    match icon {
        Icon::Overview => {
            let h = (r.width() - 3.0) / 2.0;
            for (x, y) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
                let q = Rect::from_min_size(r.min + vec2(x * (h + 3.0), y * (h + 3.0)), vec2(h, h));
                p.rect_stroke(q, CornerRadius::same(2), s, StrokeKind::Inside);
            }
        }
        Icon::History => {
            let w = r.width() / 5.0;
            for (i, f) in [0.45, 0.85, 0.65].iter().enumerate() {
                let x = r.left() + w * (i as f32 * 2.0) + w * 0.5;
                p.line_segment([pos2(x, r.bottom()), pos2(x, r.bottom() - r.height() * f)], Stroke::new(2.2, col));
            }
        }
        Icon::Settings => {
            for (y, k) in [(0.3, 0.68), (0.72, 0.32)] {
                let yy = r.top() + r.height() * y;
                p.line_segment([pos2(r.left(), yy), pos2(r.right(), yy)], s);
                p.circle(pos2(r.left() + r.width() * k, yy), 2.6, col, Stroke::NONE);
            }
        }
        Icon::Refresh => {
            let c = r.center();
            let rad = r.width() / 2.0 - 0.5;
            let a0 = -PI * 0.35;
            let a1 = a0 + PI * 1.6;
            arc(p, c, rad, a0, a1, 1.6, col, false);
            let tip = c + vec2(a1.cos(), a1.sin()) * rad;
            let dir = vec2(-a1.sin(), a1.cos());
            let side = vec2(a1.cos(), a1.sin());
            p.add(egui::Shape::convex_polygon(
                vec![tip + dir * 3.5, tip + side * 3.0 - dir * 0.5, tip - side * 3.0 - dir * 0.5],
                col,
                Stroke::NONE,
            ));
        }
        Icon::Mini => {
            p.rect_stroke(r, CornerRadius::same(2), s, StrokeKind::Inside);
            let inner = Rect::from_min_max(r.center() + vec2(0.5, 0.5), r.max - vec2(2.5, 2.5));
            p.rect_filled(inner, CornerRadius::same(1), col);
        }
        Icon::Expand | Icon::External => {
            let a = r.left_bottom() + vec2(1.0, -1.0);
            let b = r.right_top() + vec2(-1.0, 1.0);
            p.line_segment([a, b], s);
            p.line_segment([b, b - vec2(5.0, 0.0)], s);
            p.line_segment([b, b + vec2(0.0, 5.0)], s);
            if icon == Icon::Expand {
                p.line_segment([a, a + vec2(5.0, 0.0)], s);
                p.line_segment([a, a - vec2(0.0, 5.0)], s);
            }
        }
    }
}

/// The Redline mark: a mini rev counter with the needle in the red.
pub fn logo(p: &Painter, rect: Rect, t: &Palette) {
    let c = rect.center() + vec2(0.0, rect.height() * 0.06);
    let r = rect.width() * 0.4;
    let th = rect.width() * 0.11;
    arc(p, c, r, START, START + SWEEP * 0.72, th, t.text, true);
    arc(p, c, r, START + SWEEP * 0.8, START + SWEEP, th, t.accent, true);
    let a = START + SWEEP * 0.88;
    p.line_segment([c, c + vec2(a.cos(), a.sin()) * r * 0.78], Stroke::new(th * 0.7, t.accent));
    p.circle_filled(c, th * 0.75, t.text);
}
