//! Desktop alerts when a limit crosses the warning or redline threshold.
//! Each limit alerts at most once per level per reset window.

use std::collections::HashMap;

use crate::format;
use crate::model::Snapshot;

#[derive(Default)]
pub struct Notifier {
    /// limit id → (highest level alerted, reset timestamp of that window)
    sent: HashMap<String, (u8, Option<i64>)>,
}

impl Notifier {
    pub fn check(&mut self, snap: &Snapshot, warn_at: f32, critical_at: f32, enabled: bool) {
        if !snap.status.is_ok() || snap.offline {
            return;
        }
        for l in &snap.limits {
            let level = if l.used_pct >= critical_at {
                2
            } else if l.used_pct >= warn_at {
                1
            } else {
                0
            };
            let reset = l.resets_at.map(|r| r.timestamp());
            let entry = self.sent.entry(l.id.clone()).or_insert((0, reset));
            // A new window started (allow some jitter in reported reset times).
            let new_window = match (entry.1, reset) {
                (Some(a), Some(b)) => (a - b).abs() > 120,
                _ => false,
            };
            if new_window || level == 0 {
                *entry = (0, reset);
            }
            if level > entry.0 {
                entry.0 = level;
                entry.1 = reset;
                if enabled {
                    let title = if level == 2 {
                        format!("{} is at the redline", snap.provider.name())
                    } else {
                        format!("{} is getting close", snap.provider.name())
                    };
                    let mut body = format!("{}: {} used", l.full_label(), format::pct(l.used_pct));
                    if let Some(r) = l.resets_at {
                        body.push_str(&format!(", resets in {}", format::until(r)));
                    }
                    send(title, body);
                }
            }
        }
    }
}

pub fn send(title: String, body: String) {
    std::thread::spawn(move || {
        let _ = notify_rust::Notification::new().appname("Redline").summary(&title).body(&body).show();
    });
}
