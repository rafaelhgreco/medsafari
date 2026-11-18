//! Composição: liga os adaptadores concretos aos casos de uso.
//! Só configuração e fiação; nenhuma regra de negócio.

use std::sync::Arc;

use application::{GetHealth, VersionError, VersionProvider};
use axum::Router;
use domain::AppVersion;

/// Endereço de escuta do servidor.
pub const LISTEN_ADDR: &str = "127.0.0.1:3000";

/// Adaptador da porta `VersionProvider`: lê a versão definida no Cargo.
pub struct CargoVersion;

impl VersionProvider for CargoVersion {
    fn version(&self) -> Result<AppVersion, VersionError> {
        Ok(AppVersion::new(env!("CARGO_PKG_VERSION"))?)
    }
}

/// Injeção de dependência manual: adaptadores concretos nos casos de uso.
pub fn build_router() -> Router {
    let get_health = GetHealth::new(Arc::new(CargoVersion));
    adapters_http::router(Arc::new(get_health))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::Body,
        http::{Request, StatusCode},
    };
    use http_body_util::BodyExt;
    use std::net::{IpAddr, Ipv4Addr, SocketAddr};
    use tower::ServiceExt;

    #[test]
    fn ac_01_br_04_cargo_version_reads_package_version() {
        let version = CargoVersion.version().unwrap();

        assert_eq!(version.as_str(), env!("CARGO_PKG_VERSION"));
    }

    #[tokio::test]
    async fn ac_01_br_01_router_serves_health_with_package_version() {
        let request = Request::builder()
            .uri("/api/health")
            .body(Body::empty())
            .unwrap();

        let response = build_router().oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::OK);
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        let json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(json["status"], "ok");
        assert_eq!(json["version"], env!("CARGO_PKG_VERSION"));
    }

    #[test]
    fn ac_02_br_01_listens_on_127_0_0_1_3000() {
        let addr: SocketAddr = LISTEN_ADDR.parse().unwrap();

        assert_eq!(addr.ip(), IpAddr::V4(Ipv4Addr::LOCALHOST));
        assert_eq!(addr.port(), 3000);
    }
}
