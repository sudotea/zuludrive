use std::convert::Infallible;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};

use anyhow::Context;
use axum::extract::{ConnectInfo, FromRequestParts};
use axum::http::HeaderMap;
use axum::http::request::Parts;
use ipnet::IpNet;

use crate::state::AppState;

const FORWARDED_FOR_HEADER: &str = "x-forwarded-for";

#[derive(Debug, Clone, Default)]
pub struct TrustedProxies {
    networks: Vec<IpNet>,
}

impl TrustedProxies {
    pub fn parse(entries: &[String]) -> anyhow::Result<Self> {
        let networks = entries
            .iter()
            .map(|entry| parse_network(entry.trim()))
            .collect::<anyhow::Result<Vec<_>>>()?;
        Ok(Self { networks })
    }

    pub fn contains(&self, ip: IpAddr) -> bool {
        self.networks.iter().any(|network| network.contains(&ip))
    }
}

fn parse_network(entry: &str) -> anyhow::Result<IpNet> {
    if let Ok(network) = entry.parse::<IpNet>() {
        return Ok(network);
    }

    entry
        .parse::<IpAddr>()
        .map(IpNet::from)
        .with_context(|| format!("invalid trusted proxy entry: {entry}"))
}

#[derive(Debug, Clone, Copy)]
pub struct ClientIp(pub IpAddr);

impl FromRequestParts<AppState> for ClientIp {
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Self::Rejection> {
        let peer_ip = parts
            .extensions
            .get::<ConnectInfo<SocketAddr>>()
            .map(|ConnectInfo(address)| address.ip())
            .unwrap_or(IpAddr::V4(Ipv4Addr::UNSPECIFIED));

        let forwarded_for = joined_forwarded_for(&parts.headers);
        let client_ip = resolve_client_ip(peer_ip, forwarded_for.as_deref(), &state.trusted_proxies);
        Ok(Self(client_ip))
    }
}

fn joined_forwarded_for(headers: &HeaderMap) -> Option<String> {
    let values: Vec<&str> = headers
        .get_all(FORWARDED_FOR_HEADER)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .collect();

    if values.is_empty() {
        None
    } else {
        Some(values.join(","))
    }
}

pub fn resolve_client_ip(
    peer_ip: IpAddr,
    forwarded_for: Option<&str>,
    trusted_proxies: &TrustedProxies,
) -> IpAddr {
    let peer_ip = peer_ip.to_canonical();

    if !trusted_proxies.contains(peer_ip) {
        return peer_ip;
    }

    let Some(forwarded_for) = forwarded_for else {
        return peer_ip;
    };

    let mut client_ip = peer_ip;
    for entry in forwarded_for.rsplit(',') {
        let Ok(hop_ip) = entry.trim().parse::<IpAddr>() else {
            return client_ip;
        };

        client_ip = hop_ip.to_canonical();
        if !trusted_proxies.contains(client_ip) {
            return client_ip;
        }
    }

    client_ip
}

#[cfg(test)]
mod tests {
    use super::*;

    fn proxies(entries: &[&str]) -> TrustedProxies {
        let entries: Vec<String> = entries.iter().map(|entry| entry.to_string()).collect();
        TrustedProxies::parse(&entries).unwrap()
    }

    fn ip(text: &str) -> IpAddr {
        text.parse().unwrap()
    }

    #[test]
    fn untrusted_peer_ignores_header() {
        let trusted = proxies(&["10.0.0.1"]);
        let resolved = resolve_client_ip(ip("203.0.113.9"), Some("1.2.3.4"), &trusted);
        assert_eq!(resolved, ip("203.0.113.9"));
    }

    #[test]
    fn trusted_peer_uses_last_untrusted_hop() {
        let trusted = proxies(&["10.0.0.0/8"]);
        let resolved = resolve_client_ip(ip("10.0.0.1"), Some("6.6.6.6, 1.2.3.4, 10.0.0.5"), &trusted);
        assert_eq!(resolved, ip("1.2.3.4"));
    }

    #[test]
    fn trusted_peer_without_header_uses_peer() {
        let trusted = proxies(&["127.0.0.1"]);
        let resolved = resolve_client_ip(ip("127.0.0.1"), None, &trusted);
        assert_eq!(resolved, ip("127.0.0.1"));
    }

    #[test]
    fn garbage_hop_stops_at_last_valid_ip() {
        let trusted = proxies(&["10.0.0.0/8"]);
        let resolved = resolve_client_ip(ip("10.0.0.1"), Some("not-an-ip, 10.0.0.2"), &trusted);
        assert_eq!(resolved, ip("10.0.0.2"));
    }

    #[test]
    fn invalid_proxy_entry_is_rejected() {
        let entries = vec!["not-a-network".to_string()];
        assert!(TrustedProxies::parse(&entries).is_err());
    }
}
