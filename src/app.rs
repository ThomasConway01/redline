//! The application: state, background workers and the window layout.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};

use egui::{Align2, Color32, CornerRadius, Frame, Key, Margin, RichText, Sense, Stroke, StrokeKind, Ui, ViewportCommand, pos2, vec2};

use crate::LaunchArgs;
use crate::api;
use crate::config::Config;
use crate::demo;
use crate::format;
use crate::history::{Report, Scanner};
use crate::model::{PROVIDERS, ProviderId, Snapshot, Status};
use crate::notify::Notifier;
use crate::providers;
use crate::theme::{self, Palette, alpha};
use crate::ui::history::Range;
use crate::ui::widgets::{self, Icon};
use crate::ui::{self, Action, Page, View};

enum Msg {
    Snapshot(Snapshot),
    History(Arc<Report>),
}

pub struct RedlineApp {
    args: LaunchArgs,
    cfg: Config,
    page: Page,
    snaps: [Snapshot; PROVIDERS],
    errors: [Option<String>; PROVIDERS],
    busy: [bool; PROVIDERS],
    next_due: [Option<Instant>; PROVIDERS],
    fast_until: [Option<Instant>; PROVIDERS],
    history: Arc<Report>,
    history_ready: bool,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
    rescan: Option<Sender<()>>,
    applied: Option<(String, f32)>,
    mini: bool,
    restore_size: Option<egui::Vec2>,
    notifier: Notifier,
    toast: Option<(String, Instant)>,
    range: Range,
    confirm_sign_out: Option<(ProviderId, f64)>,
    pending: Vec<Action>,
    title: String,
    started: Instant,
    frames: u64,
    shot_requested: bool,
    loaded_at: Option<Instant>,
    shot_done: Arc<AtomicBool>,
    api: Option<api::Server>,
    api_state: api::SharedState,
    api_error: Option<(u16, String)>,
    api_key: String,
    api_dirty: bool,
    api_refresh_tx: Sender<()>,
    api_refresh_rx: Receiver<()>,
}

impl RedlineApp {
    pub fn new(cc: &eframe::CreationContext<'_>, args: LaunchArgs) -> Self {
        theme::install_fonts(&cc.egui_ctx);
        let (_, theme_errors) = theme::load_custom();
        let mut cfg = Config::load();
        if let Some(t) = &args.theme {
            cfg.theme = t.clone();
        }
        let (tx, rx) = mpsc::channel();
        let (snaps, history, history_ready, rescan) = if args.demo {
            (demo::snapshots(), Arc::new(demo::history()), true, None)
        } else {
            let kick = spawn_history(cc.egui_ctx.clone(), tx.clone());
            (ProviderId::ALL.map(Snapshot::loading), Arc::new(Report::default()), false, Some(kick))
        };
        cc.egui_ctx.send_viewport_cmd(ViewportCommand::MinInnerSize(vec2(720.0, 520.0)));
        let page = args.page.as_deref().and_then(Page::from_name).unwrap_or(Page::Overview);
        let (api_refresh_tx, api_refresh_rx) = mpsc::channel();
        let mut app = Self {
            cfg,
            page,
            snaps,
            errors: Default::default(),
            busy: [false; PROVIDERS],
            next_due: [None; PROVIDERS],
            fast_until: [None; PROVIDERS],
            history,
            history_ready,
            tx,
            rx,
            rescan,
            applied: None,
            mini: false,
            restore_size: None,
            notifier: Notifier::default(),
            toast: None,
            range: Range::Month,
            confirm_sign_out: None,
            pending: Vec::new(),
            title: String::new(),
            started: Instant::now(),
            frames: 0,
            shot_requested: false,
            loaded_at: None,
            shot_done: Arc::new(AtomicBool::new(false)),
            api: None,
            api_state: Default::default(),
            api_error: None,
            api_key: String::new(),
            api_dirty: true,
            api_refresh_tx,
            api_refresh_rx,
            args,
        };
        if let Some(e) = theme_errors.first() {
            app.toast(format!("Theme file skipped: {e}"));
        }
        if app.args.mini {
            app.pending.push(Action::ToggleMini);
        }
        app
    }

    fn palette(&self) -> &'static Palette {
        theme::by_id(&self.cfg.theme)
    }

    fn spawn_fetch(&mut self, ctx: &egui::Context, id: ProviderId) {
        let i = id.index();
        if self.args.demo || self.busy[i] || !self.cfg.provider(id).enabled {
            return;
        }
        self.busy[i] = true;
        let tx = self.tx.clone();
        let settings = self.cfg.provider(id).clone();
        let ctx = ctx.clone();
        std::thread::Builder::new()
            .name(format!("redline-{}", id.name().to_lowercase()))
            .spawn(move || {
                let snap = providers::fetch(id, &settings);
                let _ = tx.send(Msg::Snapshot(snap));
                ctx.request_repaint();
            })
            .ok();
    }

    fn receive(&mut self) {
        while let Ok(msg) = self.rx.try_recv() {
            self.api_dirty = true;
            match msg {
                Msg::History(r) => {
                    self.history = r;
                    self.history_ready = true;
                }
                Msg::Snapshot(s) => {
                    let i = s.provider.index();
                    self.busy[i] = false;
                    let fast = self.fast_until[i].is_some_and(|t| Instant::now() < t);
                    let wait = if fast { 6 } else { self.cfg.refresh_secs.max(30) };
                    self.next_due[i] = Some(Instant::now() + Duration::from_secs(wait));
                    match &s.status {
                        Status::Error(e) if self.snaps[i].status.is_ok() => {
                            // Keep the last good numbers; surface the error quietly.
                            self.errors[i] = Some(e.clone());
                        }
                        _ => {
                            if fast && s.status.is_ok() && !self.snaps[i].status.is_ok() {
                                self.fast_until[i] = None;
                                self.toast(format!("{} connected", s.provider.name()));
                            }
                            self.errors[i] = None;
                            self.notifier.check(&s, self.cfg.warn_at, self.cfg.critical_at, self.cfg.notifications);
                            self.snaps[i] = s;
                        }
                    }
                }
            }
        }
    }

    fn toast(&mut self, msg: impl Into<String>) {
        self.toast = Some((msg.into(), Instant::now()));
    }

    fn set_mini(&mut self, ctx: &egui::Context, on: bool) {
        if on == self.mini {
            return;
        }
        self.mini = on;
        let scale = self.cfg.ui_scale;
        if on {
            self.restore_size = ctx.input(|i| i.viewport().inner_rect.map(|r| r.size()));
            ctx.send_viewport_cmd(ViewportCommand::Decorations(false));
            ctx.send_viewport_cmd(ViewportCommand::WindowLevel(egui::WindowLevel::AlwaysOnTop));
            ctx.send_viewport_cmd(ViewportCommand::MinInnerSize(vec2(300.0, 110.0) * scale));
            ctx.send_viewport_cmd(ViewportCommand::InnerSize(ui::mini::SIZE * scale));
        } else {
            ctx.send_viewport_cmd(ViewportCommand::Decorations(true));
            ctx.send_viewport_cmd(ViewportCommand::WindowLevel(egui::WindowLevel::Normal));
            ctx.send_viewport_cmd(ViewportCommand::MinInnerSize(vec2(720.0, 520.0)));
            ctx.send_viewport_cmd(ViewportCommand::InnerSize(self.restore_size.unwrap_or(vec2(1240.0, 820.0))));
        }
    }

    fn handle(&mut self, ctx: &egui::Context, action: Action) {
        let demo = self.args.demo;
        match action {
            Action::Refresh(Some(id)) => {
                self.snaps[id.index()] =
                    if self.cfg.provider(id).enabled || demo { self.snaps[id.index()].clone() } else { Snapshot::loading(id) };
                self.spawn_fetch(ctx, id);
            }
            Action::Refresh(None) => {
                for id in ProviderId::ALL {
                    self.spawn_fetch(ctx, id);
                }
                if let Some(k) = &self.rescan {
                    let _ = k.send(());
                }
                if demo {
                    self.toast("Demo mode: data is simulated");
                }
            }
            Action::SignIn(id) | Action::SignOut(id) if demo => {
                let _ = id;
                self.toast("Demo mode: sign-in is disabled");
            }
            Action::SignIn(id) => match providers::sign_in(id, self.cfg.provider(id)) {
                Ok(()) => {
                    self.fast_until[id.index()] = Some(Instant::now() + Duration::from_secs(240));
                    self.next_due[id.index()] = Some(Instant::now() + Duration::from_secs(5));
                    self.toast(format!("Finish signing in to {} in the terminal. Redline updates by itself.", id.name()));
                }
                Err(e) => self.toast(e),
            },
            Action::SignOut(id) => match providers::sign_out(id, self.cfg.provider(id)) {
                Ok(()) => {
                    self.fast_until[id.index()] = Some(Instant::now() + Duration::from_secs(60));
                    self.next_due[id.index()] = Some(Instant::now() + Duration::from_secs(5));
                    self.toast(format!("Signing out of {}…", id.name()));
                }
                Err(e) => self.toast(e),
            },
            Action::Open(url) => {
                std::thread::spawn(move || {
                    let _ = open::that(url);
                });
            }
            Action::Go(p) => self.page = p,
            Action::ToggleMini => self.set_mini(ctx, !self.mini),
            Action::Rescan => {
                if let Some(k) = &self.rescan {
                    let _ = k.send(());
                    self.toast("Rescanning local logs…");
                }
            }
            Action::Toast(m) => self.toast(m),
            Action::ReloadThemes => {
                let (n, errors) = theme::load_custom();
                self.applied = None;
                self.api_dirty = true;
                match errors.first() {
                    Some(e) => self.toast(format!("Loaded {n} custom theme(s). Skipped {e}")),
                    None => self.toast(format!("Loaded {n} custom theme(s)")),
                }
            }
            Action::ExportTheme => match theme::export(self.palette()) {
                Ok(path) => {
                    let (_, _) = theme::load_custom();
                    if let Some(dir) = path.parent() {
                        let dir = dir.display().to_string();
                        std::thread::spawn(move || {
                            let _ = open::that(dir);
                        });
                    }
                    self.toast(format!(
                        "Saved {}. Edit it, then press Reload.",
                        path.file_name().and_then(|f| f.to_str()).unwrap_or("theme")
                    ));
                }
                Err(e) => self.toast(format!("Couldn't export theme: {e}")),
            },
        }
    }

    /// Keep the local API server in line with the settings and feed it fresh data.
    fn sync_api(&mut self, ctx: &egui::Context) {
        let want = (self.cfg.api_enabled || self.args.api).then_some(self.cfg.api_port);
        if want != self.api.as_ref().map(|s| s.port) {
            self.api = None;
            match want {
                Some(port) if self.api_error.as_ref().is_none_or(|(p, _)| *p != port) => {
                    match api::Server::start(port, self.api_state.clone(), self.api_refresh_tx.clone(), ctx.clone()) {
                        Ok(server) => {
                            self.api = Some(server);
                            self.api_error = None;
                            self.api_dirty = true;
                        }
                        Err(e) => {
                            self.toast(e.clone());
                            self.api_error = Some((port, e));
                        }
                    }
                }
                Some(_) => {}
                None => self.api_error = None,
            }
        }
        while self.api_refresh_rx.try_recv().is_ok() {
            self.pending.push(Action::Refresh(None));
        }
        if self.api.is_none() {
            return;
        }
        let enabled = ProviderId::ALL.map(|p| self.cfg.provider(p).enabled);
        let key = format!("{}|{}|{}|{enabled:?}", self.cfg.theme, self.cfg.warn_at, self.cfg.critical_at);
        if !self.api_dirty && key == self.api_key {
            return;
        }
        if let Ok(mut s) = self.api_state.write() {
            s.snaps = self.snaps.to_vec();
            s.enabled = enabled;
            s.history = self.history.clone();
            s.history_ready = self.history_ready;
            s.palette = self.palette();
            s.warn_at = self.cfg.warn_at;
            s.critical_at = self.cfg.critical_at;
            s.demo = self.args.demo;
        }
        self.api_key = key;
        self.api_dirty = false;
    }

    fn shortcuts(&mut self, ctx: &egui::Context) {
        let (cmd, keys) = ctx.input(|i| {
            let keys: Vec<Key> = [Key::R, Key::M, Key::T, Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5, Key::Num6]
                .into_iter()
                .filter(|k| i.key_pressed(*k))
                .collect();
            (i.modifiers.command, keys)
        });
        if !cmd {
            return;
        }
        for k in keys {
            let a = match k {
                Key::R => Action::Refresh(None),
                Key::M => Action::ToggleMini,
                Key::T => {
                    let all = theme::all();
                    let idx = all.iter().position(|t| t.id == self.cfg.theme).unwrap_or(0);
                    let next = all[(idx + 1) % all.len()];
                    self.cfg.theme = next.id.into();
                    self.cfg.save();
                    Action::Toast(format!("Theme: {}", next.name))
                }
                Key::Num1 => Action::Go(Page::Overview),
                Key::Num2 => Action::Go(Page::Provider(ProviderId::Claude)),
                Key::Num3 => Action::Go(Page::Provider(ProviderId::Codex)),
                Key::Num4 => Action::Go(Page::Provider(ProviderId::Antigravity)),
                Key::Num5 => Action::Go(Page::History),
                _ => Action::Go(Page::Settings),
            };
            self.pending.push(a);
        }
    }

    fn screenshot(&mut self, ctx: &egui::Context) {
        let Some(path) = self.args.screenshot.clone() else { return };
        if self.shot_done.load(Ordering::SeqCst) {
            ctx.send_viewport_cmd(ViewportCommand::Close);
            return;
        }
        ctx.request_repaint();
        // Wait for live data (bounded), then give animations time to settle.
        let loaded = self.history_ready && !self.busy.iter().any(|b| *b) && self.snaps.iter().all(|s| s.status != Status::Loading);
        let waited = self.started.elapsed();
        if self.shot_requested || self.frames < 5 || waited < Duration::from_millis(2600) || (!loaded && waited < Duration::from_secs(45)) {
            return;
        }
        if self.loaded_at.is_none() {
            self.loaded_at = Some(Instant::now());
        }
        if self.loaded_at.is_some_and(|t| t.elapsed() < Duration::from_millis(1500)) {
            return;
        }
        self.shot_requested = true;
        let done = self.shot_done.clone();
        let ctx2 = ctx.clone();
        ctx.send_viewport_cmd(ViewportCommand::Screenshot(egui::ScreenshotCallback::new(move |img| {
            if let Err(e) = save_png(&img, &path) {
                eprintln!("screenshot failed: {e}");
            }
            done.store(true, Ordering::SeqCst);
            ctx2.request_repaint();
        })));
    }

    fn window_title(&self) -> String {
        let hot = self
            .snaps
            .iter()
            .filter(|s| s.status.is_ok() && self.cfg.provider(s.provider).enabled)
            .filter_map(|s| s.headline().map(|l| (s.provider, l.used_pct)))
            .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
        match hot {
            Some((p, pct)) => format!("Redline · {} {}", p.name(), format::pct(pct)),
            None => "Redline".into(),
        }
    }
}

fn spawn_history(ctx: egui::Context, tx: Sender<Msg>) -> Sender<()> {
    let (kick_tx, kick_rx) = mpsc::channel::<()>();
    std::thread::Builder::new()
        .name("redline-history".into())
        .spawn(move || {
            let mut scanner = Scanner::default();
            loop {
                let report = scanner.scan();
                if tx.send(Msg::History(Arc::new(report))).is_err() {
                    break;
                }
                ctx.request_repaint();
                match kick_rx.recv_timeout(Duration::from_secs(180)) {
                    Ok(()) | Err(mpsc::RecvTimeoutError::Timeout) => while kick_rx.try_recv().is_ok() {},
                    Err(mpsc::RecvTimeoutError::Disconnected) => break,
                }
            }
        })
        .ok();
    kick_tx
}

fn save_png(img: &egui::ColorImage, path: &std::path::Path) -> Result<(), String> {
    let [w, h] = img.resolution();
    let mut buf = Vec::with_capacity(w * h * 4);
    for c in img.pixels() {
        buf.extend_from_slice(&[c.r(), c.g(), c.b(), 255]);
    }
    let image = image::RgbaImage::from_raw(w as u32, h as u32, buf).ok_or("bad image size")?;
    image.save(path).map_err(|e| e.to_string())
}

impl eframe::App for RedlineApp {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.frames += 1;
        let key = (self.cfg.theme.clone(), self.cfg.ui_scale);
        if self.applied.as_ref() != Some(&key) {
            theme::apply(ctx, self.palette());
            ctx.set_zoom_factor(self.cfg.ui_scale);
            self.applied = Some(key);
        }
        self.receive();
        self.sync_api(ctx);
        if !self.args.demo {
            let now = Instant::now();
            for id in ProviderId::ALL {
                let i = id.index();
                if self.cfg.provider(id).enabled && !self.busy[i] && self.next_due[i].is_none_or(|d| now >= d) {
                    self.spawn_fetch(ctx, id);
                }
            }
        }
        self.shortcuts(ctx);
        let pending = std::mem::take(&mut self.pending);
        for a in pending {
            self.handle(ctx, a);
        }
        let title = self.window_title();
        if title != self.title {
            ctx.send_viewport_cmd(ViewportCommand::Title(title.clone()));
            self.title = title;
        }
        self.screenshot(ctx);
        // Countdowns tick once a second.
        ctx.request_repaint_after(Duration::from_secs(1));
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let t = self.palette();
        let ctx = ui.ctx().clone();
        let busy = self.busy;
        let demo = self.args.demo;
        let history = self.history.clone();
        let api_running = self.api.as_ref().map(|s| s.port);
        let api_error = self.api_error.as_ref().map(|(_, e)| e.clone());
        let Self { cfg, snaps, errors, page, range, confirm_sign_out, mini, history_ready, .. } = self;
        let mut view = View {
            t,
            cfg,
            snaps,
            errors,
            busy,
            history: &history,
            history_ready: *history_ready,
            actions: Vec::new(),
            demo,
            config_changed: false,
            api_running,
            api_error,
        };

        if *mini {
            egui::CentralPanel::no_frame().show(ui, |ui| ui::mini::show(ui, &mut view));
        } else {
            egui::Panel::left("nav")
                .exact_size(228.0)
                .resizable(false)
                .show_separator_line(false)
                .frame(Frame::new().fill(t.sidebar).inner_margin(Margin::symmetric(14, 18)))
                .show(ui, |ui| sidebar(ui, &mut view, page));

            egui::CentralPanel::no_frame().frame(Frame::new().fill(t.bg)).show(ui, |ui| {
                egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                    Frame::new().inner_margin(Margin { left: 32, right: 32, top: 26, bottom: 36 }).show(ui, |ui| {
                        ui.set_max_width(ui.available_width().min(1400.0));
                        match *page {
                            Page::Overview => ui::overview::show(ui, &mut view),
                            Page::Provider(id) => ui::provider::show(ui, &mut view, id, confirm_sign_out),
                            Page::History => ui::history::show(ui, &mut view, range),
                            Page::Settings => ui::settings::show(ui, &mut view),
                        }
                    });
                });
            });
        }

        let changed = view.config_changed;
        let actions = std::mem::take(&mut view.actions);
        drop(view);
        if changed {
            self.cfg.save();
        }
        for a in actions {
            self.handle(&ctx, a);
        }
        self.paint_toast(&ctx, t);
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        self.palette().bg.to_normalized_gamma_f32()
    }
}

impl RedlineApp {
    fn paint_toast(&mut self, ctx: &egui::Context, t: &Palette) {
        let Some((msg, at)) = &self.toast else { return };
        let age = at.elapsed().as_secs_f32();
        if age > 4.0 {
            self.toast = None;
            return;
        }
        ctx.request_repaint();
        let a = (age * 6.0).min(1.0).min((4.0 - age) * 3.0);
        let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("redline-toast")));
        let g = p.layout(msg.clone(), theme::semibold(13.0), t.text, 520.0);
        let screen = ctx.content_rect();
        let size = g.size() + vec2(32.0, 20.0);
        let rect = egui::Rect::from_center_size(pos2(screen.center().x, screen.bottom() - 40.0 - size.y / 2.0 + (1.0 - a) * 10.0), size);
        p.rect(rect, CornerRadius::same(12), alpha(t.surface, a), Stroke::new(1.0, alpha(t.border, a)), StrokeKind::Inside);
        p.galley(rect.min + vec2(16.0, 10.0), g, alpha(t.text, a));
    }
}

#[derive(Clone, Copy)]
enum NavIcon {
    Icon(Icon),
    Dot(Color32),
}

fn nav_item(ui: &mut Ui, t: &Palette, selected: bool, icon: NavIcon, label: &str, right: Option<(String, Color32)>) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 36.0), Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    let p = ui.painter();
    if selected {
        p.rect_filled(rect, CornerRadius::same(9), t.surface2);
        p.rect_filled(
            egui::Rect::from_center_size(pos2(rect.left() + 1.5, rect.center().y), vec2(3.0, 16.0)),
            CornerRadius::same(2),
            t.accent,
        );
    } else if resp.hovered() {
        p.rect_filled(rect, CornerRadius::same(9), alpha(t.surface2, 0.6));
    }
    let fg = if selected || resp.hovered() { t.text } else { t.text_dim };
    let ir = egui::Rect::from_center_size(pos2(rect.left() + 22.0, rect.center().y), vec2(15.0, 15.0));
    match icon {
        NavIcon::Icon(i) => widgets::paint_icon(p, ir, i, fg),
        NavIcon::Dot(c) => {
            p.circle_filled(ir.center(), 5.0, c);
        }
    }
    p.text(pos2(rect.left() + 40.0, rect.center().y), Align2::LEFT_CENTER, label, theme::semibold(13.5), fg);
    if let Some((txt, col)) = right {
        p.text(pos2(rect.right() - 10.0, rect.center().y), Align2::RIGHT_CENTER, txt, theme::semibold(12.0), col);
    }
    resp
}

fn sidebar(ui: &mut Ui, v: &mut View<'_>, page: &mut Page) {
    let t = v.t;
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(30.0, 30.0), Sense::hover());
        widgets::logo(ui.painter(), rect, t);
        ui.add_space(2.0);
        ui.vertical(|ui| {
            ui.add_space(-2.0);
            ui.label(RichText::new("Redline").font(theme::heavy(19.0)).color(t.text));
            ui.add_space(-8.0);
            ui.label(RichText::new("AI usage, one dashboard").font(theme::regular(11.0)).color(t.text_faint));
        });
    });
    ui.add_space(22.0);

    ui.spacing_mut().item_spacing.y = 3.0;
    if nav_item(ui, t, *page == Page::Overview, NavIcon::Icon(Icon::Overview), "Overview", None).clicked() {
        *page = Page::Overview;
    }
    ui.add_space(14.0);
    ui.label(RichText::new("   PROVIDERS").font(theme::semibold(10.5)).color(t.text_faint));
    ui.add_space(2.0);
    for id in ProviderId::ALL {
        let s = v.snap(id);
        let right = if !v.cfg.provider(id).enabled {
            Some(("off".to_string(), t.text_faint))
        } else {
            match (&s.status, s.headline()) {
                (Status::Ok, Some(l)) => Some((format::pct(l.used_pct), t.level(l.used_pct, t.text_dim, v.cfg.warn_at, v.cfg.critical_at))),
                (Status::Loading, _) => None,
                (Status::Ok, None) => Some(("—".into(), t.text_faint)),
                (Status::SignedOut, _) => Some(("sign in".into(), t.text_faint)),
                (Status::NotInstalled, _) => Some(("—".into(), t.text_faint)),
                _ => Some(("!".into(), t.danger)),
            }
        };
        if nav_item(ui, t, *page == Page::Provider(id), NavIcon::Dot(t.provider(id)), id.name(), right).clicked() {
            *page = Page::Provider(id);
        }
    }
    ui.add_space(14.0);
    if nav_item(ui, t, *page == Page::History, NavIcon::Icon(Icon::History), "History", None).clicked() {
        *page = Page::History;
    }
    if nav_item(ui, t, *page == Page::Settings, NavIcon::Icon(Icon::Settings), "Settings", None).clicked() {
        *page = Page::Settings;
    }

    ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
        ui.spacing_mut().item_spacing.y = 8.0;
        let newest = v.snaps.iter().filter(|s| s.status.is_ok()).map(|s| s.fetched_at).max();
        let busy = v.busy.iter().any(|b| *b);
        ui.horizontal(|ui| {
            if busy {
                ui.add(egui::Spinner::new().size(12.0).color(t.text_faint));
                ui.label(RichText::new("Refreshing…").font(theme::regular(12.0)).color(t.text_faint));
            } else if let Some(at) = newest {
                ui.label(RichText::new(format!("Updated {}", format::ago(at))).font(theme::regular(12.0)).color(t.text_faint));
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if widgets::icon_button(ui, t, Icon::Mini, "Mini mode (Ctrl+M)").clicked() {
                    v.act(Action::ToggleMini);
                }
                if widgets::icon_button(ui, t, Icon::Refresh, "Refresh everything (Ctrl+R)").clicked() {
                    v.act(Action::Refresh(None));
                }
            });
        });
        if v.demo {
            widgets::pill(ui, "DEMO DATA", t.warn, alpha(t.warn, 0.14));
        }
    });
}
