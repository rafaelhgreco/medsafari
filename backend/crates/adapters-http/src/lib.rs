//! Adaptador HTTP: rotas, handlers finos, DTOs, erros problem+json e contrato OpenAPI.

mod auth;
mod client_ip;
mod cookie;
mod error;
mod health;
mod json;
mod openapi;
mod progress;
mod state;
#[cfg(test)]
mod test_support;

use std::sync::Arc;

use application::GetHealth;
use axum::{Router, routing::get};

pub use auth::auth_router;
pub use client_ip::ClientIp;
pub use error::{ApiError, Problem};
pub use health::HealthResponse;
pub use openapi::ApiDoc;
pub use state::AuthApi;

pub fn router(use_case: Arc<GetHealth>) -> Router {
    Router::new()
        .route("/api/health", get(health::health))
        .route("/api-docs/openapi.json", get(openapi::openapi))
        .with_state(use_case)
}

#[cfg(test)]
mod tests {
    use super::*;
    use application::{GetHealth, MockVersionProvider, VersionError};
    use axum::{
        Router,
        body::Body,
        http::{Method, Request, Response, StatusCode, header},
    };
    use domain::AppVersion;
    use http_body_util::BodyExt;
    use serde_json::Value;
    use std::sync::Arc;
    use tower::ServiceExt;

    fn app(provider: MockVersionProvider) -> Router {
        router(Arc::new(GetHealth::new(Arc::new(provider))))
    }

    fn provider_returning(version: &'static str) -> MockVersionProvider {
        let mut provider = MockVersionProvider::new();
        provider
            .expect_version()
            .returning(move || Ok(AppVersion::new(version).unwrap()));
        provider
    }

    fn failing_provider(error: fn() -> VersionError) -> MockVersionProvider {
        let mut provider = MockVersionProvider::new();
        provider.expect_version().returning(move || Err(error()));
        provider
    }

    async fn send(app: Router, method: Method, uri: &str) -> Response<Body> {
        let request = Request::builder()
            .method(method)
            .uri(uri)
            .body(Body::empty())
            .unwrap();
        app.oneshot(request).await.unwrap()
    }

    async fn json_body(response: Response<Body>) -> Value {
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        serde_json::from_slice(&bytes).unwrap()
    }

    fn content_type(response: &Response<Body>) -> &str {
        response
            .headers()
            .get(header::CONTENT_TYPE)
            .unwrap()
            .to_str()
            .unwrap()
    }

    #[tokio::test]
    async fn ac_01_br_01_health_returns_200_with_ok_and_version() {
        let response = send(app(provider_returning("1.2.3")), Method::GET, "/api/health").await;

        assert_eq!(response.status(), StatusCode::OK);
        let body = json_body(response).await;
        assert_eq!(body["status"], "ok");
        assert_eq!(body["version"], "1.2.3");
    }

    #[tokio::test]
    async fn ac_03_br_05_health_failure_is_problem_json_without_cause() {
        let provider = failing_provider(|| VersionError::Unavailable("segredo-interno".into()));

        let response = send(app(provider), Method::GET, "/api/health").await;

        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(content_type(&response), "application/problem+json");
        let body = json_body(response).await;
        assert!(!body.to_string().contains("segredo-interno"));
    }

    #[tokio::test]
    async fn ac_03_br_05_empty_version_is_problem_json() {
        let provider = failing_provider(|| AppVersion::new("").unwrap_err().into());

        let response = send(app(provider), Method::GET, "/api/health").await;

        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(content_type(&response), "application/problem+json");
    }

    #[tokio::test]
    async fn ac_08_br_05_error_body_has_problem_fields() {
        let provider = failing_provider(|| VersionError::Unavailable("x".into()));

        let body = json_body(send(app(provider), Method::GET, "/api/health").await).await;

        assert_eq!(body["type"], "about:blank");
        assert_eq!(body["title"], "Internal error");
        assert_eq!(body["status"], 500);
        assert!(body["detail"].is_string());
    }

    #[tokio::test]
    async fn ac_01_br_01_post_health_keeps_405() {
        let response = send(
            app(provider_returning("1.2.3")),
            Method::POST,
            "/api/health",
        )
        .await;

        assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);
    }

    #[tokio::test]
    async fn ac_01_br_01_unknown_route_keeps_404() {
        let response = send(app(provider_returning("1.2.3")), Method::GET, "/api/nada").await;

        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn ac_07_br_06_openapi_describes_health() {
        let response = send(
            app(provider_returning("1.2.3")),
            Method::GET,
            "/api-docs/openapi.json",
        )
        .await;

        assert_eq!(response.status(), StatusCode::OK);
        let doc = json_body(response).await;
        assert!(doc["openapi"].as_str().unwrap().starts_with("3."));
        assert!(doc["paths"]["/api/health"]["get"].is_object());
        assert!(doc["components"]["schemas"]["HealthResponse"].is_object());
        assert!(doc["components"]["schemas"]["Problem"].is_object());
    }
}
