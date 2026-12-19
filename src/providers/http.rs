//! One shared HTTP client using the operating system's TLS stack
//! (SChannel on Windows, Security.framework on macOS), so corporate proxies
//! and custom root certificates just work.

use std::sync::OnceLock;
use std::time::Duration;

use ureq::tls::{RootCerts, TlsConfig, TlsProvider};

pub fn agent() -> &'static ureq::Agent {
    static AGENT: OnceLock<ureq::Agent> = OnceLock::new();
    AGENT.get_or_init(|| {
        ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(20)))
            .http_status_as_error(false)
            .user_agent(concat!("redline/", env!("CARGO_PKG_VERSION")))
            .tls_config(TlsConfig::builder().provider(TlsProvider::NativeTls).root_certs(RootCerts::PlatformVerifier).build())
            .build()
            .into()
    })
}

/// GET a URL and return (status, body).
pub fn get(url: &str, headers: &[(&str, &str)]) -> Result<(u16, String), String> {
    let mut req = agent().get(url);
    for (k, v) in headers {
        req = req.header(*k, *v);
    }
    let mut resp = req.call().map_err(|e| network_error(&e))?;
    let status = resp.status().as_u16();
    let body = resp.body_mut().read_to_string().map_err(|e| e.to_string())?;
    Ok((status, body))
}

fn network_error(e: &ureq::Error) -> String {
    match e {
        ureq::Error::Timeout(_) => "Request timed out".into(),
        ureq::Error::HostNotFound => "Offline (host not found)".into(),
        ureq::Error::Io(_) | ureq::Error::ConnectionFailed => "Network unavailable".into(),
        other => other.to_string(),
    }
}
