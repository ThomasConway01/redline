//! Finding and running the vendors' official CLIs (`claude`, `codex`, `agy`).
//!
//! Redline never implements anyone's login flow itself. Signing in always
//! happens inside the vendor's own CLI, in a real terminal window.

use std::ffi::OsString;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

/// Directories that commonly hold CLIs but are often missing from the PATH a
/// GUI app inherits (especially on macOS, where apps don't see your shell rc).
fn extra_dirs() -> Vec<PathBuf> {
    let mut v = Vec::new();
    let home = dirs::home_dir();
    if cfg!(windows) {
        if let Some(d) = dirs::data_dir() {
            v.push(d.join("npm")); // %APPDATA%\npm
        }
        if let Some(d) = dirs::data_local_dir() {
            v.push(d.join("agy").join("bin"));
            v.push(d.join("Programs").join("agy").join("bin"));
            v.push(d.join("pnpm"));
            v.push(d.join("Volta").join("bin"));
        }
        if let Some(h) = &home {
            v.push(h.join(".local").join("bin"));
            v.push(h.join(".bun").join("bin"));
            v.push(h.join("scoop").join("shims"));
        }
    } else {
        for d in ["/opt/homebrew/bin", "/usr/local/bin", "/usr/bin", "/bin", "/snap/bin"] {
            v.push(PathBuf::from(d));
        }
        if let Some(h) = &home {
            for d in [
                ".local/bin",
                ".claude/local",
                ".npm-global/bin",
                ".bun/bin",
                ".volta/bin",
                ".cargo/bin",
                ".agy/bin",
                "Library/pnpm",
                ".local/share/pnpm",
            ] {
                v.push(h.join(d));
            }
            // nvm installs: pick every node version's bin dir.
            if let Ok(rd) = std::fs::read_dir(h.join(".nvm/versions/node")) {
                for e in rd.flatten() {
                    v.push(e.path().join("bin"));
                }
            }
        }
    }
    v
}

/// All directories to search, PATH first.
pub fn search_path() -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = std::env::var_os("PATH").map(|p| std::env::split_paths(&p).collect()).unwrap_or_default();
    for d in extra_dirs() {
        if !dirs.contains(&d) {
            dirs.push(d);
        }
    }
    dirs
}

/// PATH value for child processes, so npm shims can find `node`.
fn child_path(program: &Path) -> OsString {
    let mut dirs = Vec::new();
    if let Some(parent) = program.parent() {
        dirs.push(parent.to_path_buf());
    }
    dirs.extend(search_path());
    std::env::join_paths(dirs).unwrap_or_default()
}

/// Locate a CLI by name, honouring an explicit override path.
pub fn find(name: &str, override_path: &str) -> Option<PathBuf> {
    let o = override_path.trim();
    if !o.is_empty() {
        let p = PathBuf::from(o);
        return p.is_file().then_some(p);
    }
    let candidates: Vec<String> =
        if cfg!(windows) { ["exe", "cmd", "bat"].iter().map(|ext| format!("{name}.{ext}")).collect() } else { vec![name.to_string()] };
    for dir in search_path() {
        for c in &candidates {
            let p = dir.join(c);
            if p.is_file() {
                return Some(p);
            }
        }
    }
    None
}

/// A `Command` that never flashes a console window on Windows.
pub fn command(program: &Path) -> Command {
    let mut cmd = Command::new(program);
    cmd.env("PATH", child_path(program));
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

pub struct Output {
    pub success: bool,
    pub stdout: String,
    pub stderr: String,
}

const MAX_OUTPUT: u64 = 4 * 1024 * 1024;

/// Run a command to completion with a hard timeout. Stdin is closed so a
/// signed-out CLI can never sit waiting on an interactive prompt.
pub fn run(mut cmd: Command, timeout: Duration) -> Result<Output, String> {
    cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = cmd.spawn().map_err(|e| format!("could not start: {e}"))?;
    let out = child.stdout.take().map(reader);
    let err = child.stderr.take().map(reader);
    let start = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(s)) => break s,
            Ok(None) if start.elapsed() > timeout => {
                kill_tree(&mut child);
                return Err(format!("timed out after {}s", timeout.as_secs()));
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(40)),
            Err(e) => return Err(e.to_string()),
        }
    };
    let collect = |h: Option<std::thread::JoinHandle<String>>| h.and_then(|h| h.join().ok()).unwrap_or_default();
    Ok(Output { success: status.success(), stdout: collect(out), stderr: collect(err) })
}

fn reader<R: Read + Send + 'static>(r: R) -> std::thread::JoinHandle<String> {
    std::thread::spawn(move || {
        let mut buf = Vec::new();
        let _ = r.take(MAX_OUTPUT).read_to_end(&mut buf);
        String::from_utf8_lossy(&buf).into_owned()
    })
}

/// Kill a child and (on Windows) everything it spawned, e.g. node behind a `.cmd` shim.
pub fn kill_tree(child: &mut Child) {
    #[cfg(windows)]
    {
        let mut tk = Command::new("taskkill");
        tk.args(["/T", "/F", "/PID", &child.id().to_string()]);
        tk.stdout(Stdio::null()).stderr(Stdio::null());
        use std::os::windows::process::CommandExt;
        tk.creation_flags(0x0800_0000);
        let _ = tk.status();
    }
    let _ = child.kill();
    let _ = child.wait();
}

/// Open a visible terminal window running `program args…`, so the user can
/// complete the vendor's own interactive sign-in.
pub fn open_in_terminal(title: &str, program: &Path, args: &[&str]) -> Result<(), String> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let mut line = format!("\"{}\"", program.display());
        for a in args {
            line.push(' ');
            line.push_str(a);
        }
        // `start "title" cmd /K ""C:\path\tool.cmd" args"`: the outer quotes
        // are stripped by cmd, leaving a correctly quoted program path.
        let raw = format!("/C start \"{title}\" cmd /K \"{line}\"");
        Command::new("cmd")
            .raw_arg(raw)
            .env("PATH", child_path(program))
            .creation_flags(0x0800_0000)
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
    #[cfg(target_os = "macos")]
    {
        let _ = title;
        let mut line = shell_quote(&program.to_string_lossy());
        for a in args {
            line.push(' ');
            line.push_str(&shell_quote(a));
        }
        let script_line = line.replace('\\', "\\\\").replace('"', "\\\"");
        Command::new("osascript")
            .args([
                "-e",
                &format!("tell application \"Terminal\" to do script \"{script_line}\""),
                "-e",
                "tell application \"Terminal\" to activate",
            ])
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let _ = title;
        let mut line = shell_quote(&program.to_string_lossy());
        for a in args {
            line.push(' ');
            line.push_str(&shell_quote(a));
        }
        let hold = format!("{line}; echo; read -p 'Press Enter to close…' _");
        let terminals: [(&str, &[&str]); 5] = [
            ("x-terminal-emulator", &["-e", "sh", "-c"]),
            ("gnome-terminal", &["--", "sh", "-c"]),
            ("konsole", &["-e", "sh", "-c"]),
            ("kitty", &["sh", "-c"]),
            ("xterm", &["-e", "sh", "-c"]),
        ];
        for (term, pre) in terminals {
            let mut c = Command::new(term);
            c.args(pre).arg(&hold).env("PATH", child_path(program));
            if c.spawn().is_ok() {
                return Ok(());
            }
        }
        Err("no terminal emulator found".into())
    }
}

#[cfg(unix)]
fn shell_quote(s: &str) -> String {
    if s.chars().all(|c| c.is_ascii_alphanumeric() || "-_./:=".contains(c)) {
        s.to_string()
    } else {
        format!("'{}'", s.replace('\'', "'\\''"))
    }
}
