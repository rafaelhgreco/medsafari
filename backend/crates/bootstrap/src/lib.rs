//! Composição: liga os adaptadores concretos aos casos de uso.
//! Só configuração e fiação; nenhuma regra de negócio.

mod config;
mod infra;

use std::sync::Arc;

use adapters_http::AuthApi;
use adapters_postgres::{PgPool, PgStore};
use application::{
    AcceptTerms, AuthSettings, CompleteSignup, EmailSender, GetHealth, RecordAttempt,
    RequestAccess, SessionService, SyncProgress, VerifyAccess, VersionError, VersionProvider,
};
use axum::Router;
use domain::{AppVersion, SessionPolicy};

pub use config::{Config, ConfigError, EmailProvider};
use infra::{
    BackgroundEmailSender, EnvTermsPolicy, HmacHasher, LogEmailSender, OsIdGenerator,
    OsSecretGenerator, SystemClock,
};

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
pub fn build_router(config: &Config, pool: PgPool) -> Router {
    let email: Arc<dyn EmailSender> = match config.email {
        EmailProvider::DevLog => Arc::new(BackgroundEmailSender::new(Arc::new(LogEmailSender))),
    };
    build_router_with_email(config, pool, email)
}

/// Como `build_router`, mas com o remetente de e-mail escolhido por quem chama
/// (os testes de fluxo completo usam um que captura o link e o código).
pub fn build_router_with_email(
    config: &Config,
    pool: PgPool,
    email: Arc<dyn EmailSender>,
) -> Router {
    let get_health = GetHealth::new(Arc::new(CargoVersion));

    let store = Arc::new(PgStore::new(pool));
    let clock = Arc::new(SystemClock);
    let ids = Arc::new(OsIdGenerator);
    let secrets = Arc::new(OsSecretGenerator);
    let hasher = Arc::new(HmacHasher::new(&config.auth_secret));
    let terms = Arc::new(
        EnvTermsPolicy::new(&config.terms_version, &config.privacy_version)
            // `Config` já recusa versão em branco, então isto só falha por bug de configuração.
            .expect("configured document versions are valid"),
    );
    let settings = AuthSettings {
        app_base_url: config.app_base_url.clone(),
        ..AuthSettings::default()
    };

    let sessions = Arc::new(SessionService::new(
        store.clone(),
        store.clone(),
        secrets.clone(),
        hasher.clone(),
        clock.clone(),
        ids.clone(),
        terms.clone(),
        SessionPolicy::default(),
    ));
    let api = Arc::new(AuthApi {
        request_access: Arc::new(RequestAccess::new(
            store.clone(),
            secrets.clone(),
            hasher.clone(),
            ids.clone(),
            email,
            clock.clone(),
            settings.clone(),
        )),
        verify: Arc::new(VerifyAccess::new(
            store.clone(),
            store.clone(),
            store.clone(),
            sessions.clone(),
            secrets,
            hasher.clone(),
            clock.clone(),
            terms.clone(),
            settings.clone(),
        )),
        signup: Arc::new(CompleteSignup::new(
            store.clone(),
            store.clone(),
            sessions.clone(),
            ids,
            hasher,
            clock.clone(),
            terms.clone(),
        )),
        accept_terms: Arc::new(AcceptTerms::new(store.clone(), clock.clone(), terms)),
        sync: Arc::new(SyncProgress::new(store.clone(), clock.clone(), settings)),
        record: Arc::new(RecordAttempt::new(store, clock)),
        sessions,
        client_ip_header: config.trusted_ip_header.clone(),
    });

    adapters_http::router(Arc::new(get_health)).merge(adapters_http::auth_router(api))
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

    /// Configuração de teste: o pool é preguiçoso, então nenhum teste daqui precisa de banco.
    fn test_router() -> axum::Router {
        let config = Config::from_lookup(|key| {
            match key {
                "DATABASE_URL" => Some("postgres://u:p@127.0.0.1:1/none"),
                "AUTH_SECRET" => Some("0123456789abcdef0123456789abcdef"),
                "TERMS_VERSION" => Some("2"),
                "PRIVACY_VERSION" => Some("2"),
                "APP_ENV" => Some("dev"),
                _ => None,
            }
            .map(str::to_string)
        })
        .unwrap();
        let pool = adapters_postgres::connect_lazy(&config.database_url).unwrap();
        build_router(&config, pool)
    }

    #[tokio::test]
    async fn ac_01_br_01_router_serves_health_with_package_version() {
        let request = Request::builder()
            .uri("/api/health")
            .body(Body::empty())
            .unwrap();

        let response = test_router().oneshot(request).await.unwrap();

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

    #[tokio::test]
    async fn ac_20_br_10_router_requires_session_on_protected_routes() {
        for (method, uri) in [
            ("GET", "/api/auth/session"),
            ("POST", "/api/auth/logout"),
            ("POST", "/api/progress/sync"),
        ] {
            let request = Request::builder()
                .method(method)
                .uri(uri)
                .body(Body::empty())
                .unwrap();

            let response = test_router().oneshot(request).await.unwrap();

            assert_eq!(
                response.status(),
                StatusCode::UNAUTHORIZED,
                "{method} {uri}"
            );
        }
    }

    #[tokio::test]
    async fn ac_04_br_24_router_serves_public_access_route_and_validates_email() {
        let request = Request::builder()
            .method("POST")
            .uri("/api/auth/access-requests")
            .header("content-type", "application/json")
            .body(Body::from(r#"{"email":"nao-e-email"}"#))
            .unwrap();

        let response = test_router().oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        let json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(json["title"], "Invalid Email Format");
    }

    #[tokio::test]
    async fn ac_01_br_01_router_serves_the_openapi_document_with_auth_routes() {
        let request = Request::builder()
            .uri("/api-docs/openapi.json")
            .body(Body::empty())
            .unwrap();

        let response = test_router().oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::OK);
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        let json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert!(json["paths"]["/api/auth/verify"]["post"].is_object());
    }
}
