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

/// Estados de API que sabem qual cabeçalho de proxy confiável carrega o IP do cliente.
pub trait ClientIpSource {
    fn client_ip_header(&self) -> Option<&str>;
}

impl ClientIpSource for AuthApi {
    fn client_ip_header(&self) -> Option<&str> {
        self.client_ip_header.as_deref()
    }
}

impl<S: ClientIpSource + Send + Sync + 'static> FromRequestParts<Arc<S>> for ClientIp {
    type Rejection = Infallible;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &Arc<S>,
    ) -> Result<Self, Self::Rejection> {
        let socket = parts
            .extensions
            .get::<ConnectInfo<SocketAddr>>()
            .map(|info| info.0);
        Ok(Self(resolve(
            state.client_ip_header(),
            &parts.headers,
            socket,
        )))
    }
}

#[cfg(test)]
#[path = "__tests__/client_ip.test.rs"]
mod tests;
