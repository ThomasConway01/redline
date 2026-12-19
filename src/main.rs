// Hide the console window on Windows release builds.
#![cfg_attr(all(not(debug_assertions), target_os = "windows"), windows_subsystem = "windows")]

//! # Redline
//!
//! One native dashboard for every AI coding limit: Claude, Codex and
//! Antigravity. Built with Rust + egui. No Electron, no telemetry.

mod api;
mod app;
mod config;
mod demo;
mod format;
mod headless;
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
    /// Print usage as JSON instead of opening a window.
    pub json: bool,
    /// Serve the local API for this run, whatever the saved setting says.
    pub api: bool,
}

const HELP: &str = "\
Redline: one native dashboard for every AI coding limit.

USAGE:
    redline [OPTIONS]          Open the dashboard
    redline --json             Print live usage as JSON and exit (for scripts)
    redline mcp                Run as an MCP server on stdio (for AI agents)

OPTIONS:
    --demo                 Use simulated data (no accounts needed)
    --mini                 Start in mini mode (always-on-top HUD)
    --api                  Serve the local API (http://127.0.0.1:8276) for this run
    --theme <id>           Start with a theme (e.g. redline, nord, dracula)
    --page <name>          overview | claude | codex | antigravity | history | settings
    --size <WxH>           Initial window size, e.g. 1280x820
    --screenshot <file>    Render, save a PNG to <file>, and exit
    --list-themes          Print every theme id (built-in and your own)
    -V, --version          Print version
    -h, --help             Print this help
";

/// Release builds on Windows are GUI-subsystem apps with no console. Borrow
/// the terminal we were started from so `--help` and friends can print.
/// Output that is already redirected (a pipe or file) is left alone.
pub fn attach_console() {
    #[cfg(windows)]
    // SAFETY: plain Win32 calls with constant arguments; failure is harmless.
    unsafe {
        use windows_sys::Win32::System::Console::{ATTACH_PARENT_PROCESS, AttachConsole, GetStdHandle, STD_OUTPUT_HANDLE};
        let out = GetStdHandle(STD_OUTPUT_HANDLE);
        if out.is_null() || out as isize == -1 {
            AttachConsole(ATTACH_PARENT_PROCESS);
        }
    }
}

fn parse_args() -> LaunchArgs {
    if std::env::args().skip(1).any(|a| matches!(a.as_str(), "-h" | "--help" | "-V" | "--version" | "--list-themes" | "--json")) {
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
                theme::load_custom();
                for t in theme::all() {
                    println!("{:<20} {:<20} {}", t.id, t.name, if t.minimal() { "minimal" } else { "rich" });
                }
                std::process::exit(0);
            }
            "--json" => a.json = true,
            "--api" => a.api = true,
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
    if std::env::args().nth(1).as_deref() == Some("mcp") {
        let demo = std::env::args().any(|a| a == "--demo");
        std::process::exit(headless::mcp(demo));
    }
    let args = parse_args();
    if args.json {
        std::process::exit(headless::print_json(args.demo));
    }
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
