//! 🧊 CUBE: ssrf
//! 📅 DATE: 2026-12-21
//! 🎯 PURPOSE: refuse relay URLs that target private, loopback, metadata or non-HTTP hosts.
//! 🔲 FACES: input → URL/host/ip | output → safe Url | errors → human reason
//! 🧬 KIND: Law | REPLACE: tests cover public IPs without network
//! 🧩 NEIGHBORS: relay pump | ⚡ PATH: sync checks; DNS only on relay request
use std::net::IpAddr;
use url::{Host, Url};

/// True only for globally routable addresses; mirrors reserved ranges on purpose.
#[must_use]
pub fn ip_is_public(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            let o = v4.octets();
            !(v4.is_loopback()
                || v4.is_private()
                || v4.is_link_local()
                || v4.is_unspecified()
                || v4.is_broadcast()
                || v4.is_multicast()
                || v4.is_documentation()
                || (o[0] == 100 && (64..=127).contains(&o[1]))
                || (o[0] == 198 && (o[1] == 18 || o[1] == 19))
                || o[0] == 0
                || o[0] >= 240)
        }
        IpAddr::V6(v6) => {
            let seg = v6.segments();
            !(v6.is_loopback()
                || v6.is_unspecified()
                || v6.is_multicast()
                || (seg[0] & 0xfe00) == 0xfc00
                || (seg[0] & 0xffc0) == 0xfe80
                || (seg[0] == 0x2001 && seg[1] == 0x0db8)
                || (seg[0] == 0 && seg[1] == 0 && seg[2] == 0 && seg[3] == 0 && seg[4] == 0 && seg[5] == 0xffff))
        }
    }
}

#[must_use]
pub fn host_is_blocked(host: &str) -> bool {
    let h = host.trim_end_matches('.').to_ascii_lowercase();
    h == "localhost" || h.ends_with(".localhost") || h.ends_with(".local") || h == "metadata.google.internal" || h == "metadata" || h.is_empty()
}

/// Sync validation for literals: scheme, credentials, hostname and literal IP.
pub fn validate_url(raw: &str) -> Result<Url, String> {
    let url = Url::parse(raw.trim()).map_err(|e| format!("bad url: {e}"))?;
    if !matches!(url.scheme(), "http" | "https") {
        return Err("only http/https streams are allowed".into());
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err("credentials in stream url are forbidden".into());
    }
    let host = url.host().ok_or_else(|| "stream url has no host".to_owned())?;
    match host {
        Host::Ipv4(v4) if !ip_is_public(IpAddr::V4(v4)) => return Err("private ip is blocked".into()),
        Host::Ipv6(v6) if !ip_is_public(IpAddr::V6(v6)) => return Err("private ip is blocked".into()),
        Host::Domain(domain) if host_is_blocked(domain) => return Err("local host is blocked".into()),
        _ => {}
    }
    Ok(url)
}

/// Validate and resolve DNS; every resolved address must be public.
pub async fn validate_public_url(raw: &str) -> Result<Url, String> {
    let url = validate_url(raw)?;
    let host = url.host_str().ok_or_else(|| "no host".to_owned())?.to_owned();
    if !matches!(url.host(), Some(Host::Ipv4(_) | Host::Ipv6(_))) {
        let port = url.port_or_known_default().unwrap_or(80);
        let addrs = tokio::net::lookup_host((host.as_str(), port)).await.map_err(|e| format!("dns: {e}"))?;
        let mut seen = false;
        for addr in addrs {
            seen = true;
            if !ip_is_public(addr.ip()) {
                return Err("host resolves to a private ip".into());
            }
        }
        if !seen {
            return Err("host resolved to no addresses".into());
        }
    }
    Ok(url)
}
