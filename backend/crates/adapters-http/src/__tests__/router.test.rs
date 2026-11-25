use super::*;

use application::modules::health::{GetHealth, MockVersionProvider};

use axum::{
    Router,
    body::Body,
    http::{Method, Request, Response, StatusCode},
};

use domain::modules::health::AppVersion;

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

async fn send(app: Router, method: Method, uri: &str) -> Response<Body> {
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .body(Body::empty())
        .unwrap();
    app.oneshot(request).await.unwrap()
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
async fn ac_13_br_20_get_on_verify_route_is_405() {
    for uri in [
        "/api/auth/verify",
        "/api/auth/access-requests",
        "/api/auth/signup",
    ] {
        let request = Request::builder()
            .method(Method::GET)
            .uri(uri)
            .body(Body::empty())
            .unwrap();

        let response = auth_router(crate::test_support::Ports::new().api())
            .oneshot(request)
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED, "{uri}");
    }
}
