//! Small, dependency-free formatting helpers.

use chrono::{DateTime, Duration, Local, Utc};

/// `950`, `12.3K`, `4.56M`, `1.2B`.
pub fn tokens(n: u64) -> String {
    let f = n as f64;
    if n < 1_000 {
        n.to_string()
    } else if n < 1_000_000 {
        trim(format!("{:.1}", f / 1e3)) + "K"
    } else if n < 1_000_000_000 {
        trim(format!("{:.2}", f / 1e6)) + "M"
    } else {
        trim(format!("{:.2}", f / 1e9)) + "B"
    }
}

fn trim(s: String) -> String {
    if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s }
}

/// `1,234,567`.
pub fn thousands(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::with_capacity(s.len() + s.len() / 3);
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// `$0.42`, `$12.30`, `$1,234`.
pub fn usd(x: f64) -> String {
    if x <= 0.0 {
        "$0".into()
    } else if x < 0.01 {
        "<$0.01".into()
    } else if x < 1000.0 {
        format!("${x:.2}")
    } else {
        format!("${}", thousands(x.round() as u64))
    }
}

/// `72%`, `<1%`.
pub fn pct(p: f32) -> String {
    if p > 0.0 && p < 1.0 { "<1%".into() } else { format!("{:.0}%", p.clamp(0.0, 100.0)) }
}

/// Compact duration: `now`, `45s`, `12m`, `2h 14m`, `3d 4h`.
pub fn duration(d: Duration) -> String {
    let s = d.num_seconds();
    if s <= 0 {
        return "now".into();
    }
    let (days, hours, mins) = (s / 86_400, (s % 86_400) / 3_600, (s % 3_600) / 60);
    if days > 0 {
        if hours > 0 { format!("{days}d {hours}h") } else { format!("{days}d") }
    } else if hours > 0 {
        if mins > 0 { format!("{hours}h {mins}m") } else { format!("{hours}h") }
    } else if mins > 0 {
        format!("{mins}m")
    } else {
        format!("{s}s")
    }
}

/// "resets in 2h 14m" style countdown to a timestamp.
pub fn until(t: DateTime<Utc>) -> String {
    duration(t - Utc::now())
}

/// `just now`, `12s ago`, `3m ago`.
pub fn ago(t: DateTime<Utc>) -> String {
    let s = (Utc::now() - t).num_seconds();
    if s < 5 { "just now".into() } else { format!("{} ago", duration(Duration::seconds(s))) }
}

/// Local wall-clock time of a reset: `Today 21:50`, `Tue 01:00`, `Dec 28`.
pub fn reset_clock(t: DateTime<Utc>) -> String {
    let local = t.with_timezone(&Local);
    let now = Local::now();
    let days = (local.date_naive() - now.date_naive()).num_days();
    match days {
        0 => format!("Today {}", local.format("%H:%M")),
        1 => format!("Tomorrow {}", local.format("%H:%M")),
        2..=6 => local.format("%a %H:%M").to_string(),
        _ => local.format("%b %-d").to_string(),
    }
}

/// Human name for a rate-limit window length in minutes.
pub fn window_name(mins: i64) -> String {
    match mins {
        300 => "5-hour".into(),
        1_440 => "Daily".into(),
        10_080 => "Weekly".into(),
        43_200 | 43_800 | 44_640 => "Monthly".into(),
        m if m > 0 && m % 1_440 == 0 => format!("{}-day", m / 1_440),
        m if m > 0 && m % 60 == 0 => format!("{}-hour", m / 60),
        m => format!("{m}-min"),
    }
}

/// Privacy mode: `ada@example.com` → `a•••@example.com`.
pub fn mask_email(e: &str) -> String {
    match e.split_once('@') {
        Some((user, domain)) => {
            let first: String = user.chars().take(1).collect();
            format!("{first}•••@{domain}")
        }
        None => "•••".into(),
    }
}

/// Title-case a plan identifier: `pro` → `Pro`, `max_20x` → `Max 20x`.
pub fn plan_name(raw: &str) -> String {
    raw.split(['_', '-', ' '])
        .filter(|w| !w.is_empty())
        .map(|w| {
            let mut c = w.chars();
            match c.next() {
                Some(f) if w.chars().all(|ch| ch.is_ascii_digit() || ch == 'x') => f.to_string() + c.as_str(),
                Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_formatting() {
        assert_eq!(tokens(950), "950");
        assert_eq!(tokens(12_300), "12.3K");
        assert_eq!(tokens(1_000), "1K");
        assert_eq!(tokens(4_560_000), "4.56M");
        assert_eq!(tokens(1_200_000_000), "1.2B");
    }

    #[test]
    fn thousands_separators() {
        assert_eq!(thousands(0), "0");
        assert_eq!(thousands(1_234_567), "1,234,567");
        assert_eq!(thousands(999), "999");
    }

    #[test]
    fn durations() {
        assert_eq!(duration(Duration::seconds(45)), "45s");
        assert_eq!(duration(Duration::minutes(12)), "12m");
        assert_eq!(duration(Duration::minutes(134)), "2h 14m");
        assert_eq!(duration(Duration::hours(76)), "3d 4h");
        assert_eq!(duration(Duration::seconds(-3)), "now");
    }

    #[test]
    fn window_names() {
        assert_eq!(window_name(300), "5-hour");
        assert_eq!(window_name(10_080), "Weekly");
        assert_eq!(window_name(43_200), "Monthly");
        assert_eq!(window_name(120), "2-hour");
    }

    #[test]
    fn plans_and_emails() {
        assert_eq!(plan_name("pro"), "Pro");
        assert_eq!(plan_name("max_20x"), "Max 20x");
        assert_eq!(mask_email("ada@example.com"), "a•••@example.com");
        assert_eq!(pct(0.4), "<1%");
        assert_eq!(pct(72.4), "72%");
    }
}
