//! Identifica o cliente para os limites por IP.

use std::convert::Infallible;
use std::net::SocketAddr;
use std::sync::Arc;

use axum::{
    extract::{ConnectInfo, FromRequestParts},
    http::{HeaderMap, request::Parts},
};

use crate::AuthApi;

/// IP do cliente: cabeçalho de proxy confiável (se configurado), senão o socket.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientIp(pub String);

pub(crate) fn resolve(
    trusted_header: Option<&str>,
    headers: &HeaderMap,
    socket: Option<SocketAddr>,
) -> String {
    let from_header = trusted_header
        .and_then(|name| headers.get(name))
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(',').next())
        .map(str::trim)
        .filter(|ip| !ip.is_empty());
    match (from_header, socket) {
        (Some(ip), _) => ip.to_string(),
        (None, Some(addr)) => addr.ip().to_string(),
        (None, None) => "unknown".to_string(),
    }
}

impl FromRequestParts<Arc<AuthApi>> for ClientIp {
    type Rejection = Infallible;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &Arc<AuthApi>,
    ) -> Result<Self, Self::Rejection> {
        let socket = parts
            .extensions
            .get::<ConnectInfo<SocketAddr>>()
            .map(|info| info.0);
        Ok(Self(resolve(
            state.client_ip_header.as_deref(),
            &parts.headers,
            socket,
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::{HeaderMap, HeaderValue};

    fn headers(name: &'static str, value: &str) -> HeaderMap {
        let mut headers = HeaderMap::new();
        headers.insert(name, HeaderValue::from_str(value).unwrap());
        headers
    }

    fn socket() -> Option<SocketAddr> {
        Some("10.0.0.7:5000".parse().unwrap())
    }

    #[test]
    fn ac_07_br_09_trusted_header_is_used_when_configured() {
        let map = headers("x-forwarded-for", "203.0.113.9, 10.0.0.1");

        let ip = resolve(Some("x-forwarded-for"), &map, socket());

        assert_eq!(ip, "203.0.113.9");
    }

    #[test]
    fn ac_07_br_09_header_is_ignored_when_not_configured() {
        let map = headers("x-forwarded-for", "203.0.113.9");

        assert_eq!(resolve(None, &map, socket()), "10.0.0.7");
    }

    #[test]
    fn ac_07_br_09_falls_back_to_socket_when_header_is_missing_or_blank() {
        assert_eq!(
            resolve(Some("x-forwarded-for"), &HeaderMap::new(), socket()),
            "10.0.0.7"
        );
        let blank = headers("x-forwarded-for", "  ");
        assert_eq!(
            resolve(Some("x-forwarded-for"), &blank, socket()),
            "10.0.0.7"
        );
    }

    #[test]
    fn ac_07_br_09_unknown_when_nothing_identifies_the_client() {
        assert_eq!(resolve(None, &HeaderMap::new(), None), "unknown");
    }
}
