// Hide the console window on Windows release builds.
#![cfg_attr(all(not(debug_assertions), target_os = "windows"), windows_subsystem = "windows")]

//! # Redline
//!
//! One native dashboard for every AI coding limit: Claude, Codex and
//! Antigravity. Built with Rust + egui. No Electron, no telemetry.

mod app;
mod config;
mod demo;
mod format;
mod history;
mod model;
mod notify;
mod pricing;
mod providers;
mod theme;
mod ui;

use std::path::PathBuf;
use std::sync::Arc;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const REPO_URL: &str = "https://github.com/ThomasConway01/redline";

/// Command-line options (all optional).
#[derive(Clone, Debug, Default)]
pub struct LaunchArgs {
    /// Show simulated data instead of reading real accounts.
    pub demo: bool,
    /// Save a PNG of the window to this path, then exit.
    pub screenshot: Option<PathBuf>,
    pub page: Option<String>,
    pub theme: Option<String>,
    pub size: Option<(f32, f32)>,
    pub mini: bool,
}

const HELP: &str = "\
Redline: one native dashboard for every AI coding limit.

USAGE:
    redline [OPTIONS]

OPTIONS:
    --demo                 Use simulated data (no accounts needed)
    --mini                 Start in mini mode (always-on-top HUD)
    --theme <id>           Start with a theme (e.g. redline, nord, dracula)
    --page <name>          overview | claude | codex | antigravity | history | settings
    --size <WxH>           Initial window size, e.g. 1280x820
    --screenshot <file>    Render, save a PNG to <file>, and exit
    --list-themes          Print the built-in theme ids
    -V, --version          Print version
    -h, --help             Print this help
";

/// Release builds on Windows are GUI-subsystem apps with no console. Borrow
/// the terminal we were started from so `--help` and friends can print.
fn attach_console() {
    #[cfg(windows)]
    // SAFETY: plain Win32 call with a constant argument; failure is harmless.
    unsafe {
        use windows_sys::Win32::System::Console::{ATTACH_PARENT_PROCESS, AttachConsole};
        AttachConsole(ATTACH_PARENT_PROCESS);
    }
}

fn parse_args() -> LaunchArgs {
    if std::env::args().skip(1).any(|a| matches!(a.as_str(), "-h" | "--help" | "-V" | "--version" | "--list-themes")) {
        attach_console();
    }
    let mut a = LaunchArgs::default();
    let mut it = std::env::args().skip(1);
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--demo" => a.demo = true,
            "--mini" => a.mini = true,
            "--theme" => a.theme = it.next(),
            "--page" => a.page = it.next(),
            "--screenshot" => a.screenshot = it.next().map(PathBuf::from),
            "--size" => {
                a.size = it.next().and_then(|s| {
                    let (w, h) = s.split_once(['x', 'X'])?;
                    Some((w.parse().ok()?, h.parse().ok()?))
                })
            }
            "--list-themes" => {
                for t in theme::THEMES {
                    println!("{:<18} {}", t.id, t.name);
                }
                std::process::exit(0);
            }
            "-V" | "--version" => {
                println!("redline {VERSION}");
                std::process::exit(0);
            }
            "-h" | "--help" => {
                print!("{HELP}");
                std::process::exit(0);
            }
            other => eprintln!("redline: ignoring unknown argument `{other}` (see --help)"),
        }
    }
    a
}

fn main() -> eframe::Result {
    let args = parse_args();
    let (w, h) = args.size.unwrap_or((1240.0, 820.0));

    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Redline")
        .with_app_id("redline")
        .with_inner_size([w, h])
        .with_min_inner_size([300.0, 110.0]);
    if let Ok(icon) = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon-256.png")) {
        viewport = viewport.with_icon(Arc::new(icon));
    }

    let options = eframe::NativeOptions { viewport, centered: true, ..Default::default() };
    eframe::run_native("Redline", options, Box::new(move |cc| Ok(Box::new(app::RedlineApp::new(cc, args)))))
}
