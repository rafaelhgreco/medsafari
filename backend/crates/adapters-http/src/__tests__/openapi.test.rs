use crate::router;

use application::modules::health::{GetHealth, MockVersionProvider};

use axum::{
    Router,
    body::Body,
    http::{Method, Request, Response, StatusCode},
};

use domain::modules::health::AppVersion;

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

async fn openapi_doc() -> serde_json::Value {
    let app = router(Arc::new(GetHealth::new(Arc::new(
        MockVersionProvider::new(),
    ))));
    json_body(send(app, Method::GET, "/api-docs/openapi.json").await).await
}

#[tokio::test]
async fn ac_01_br_04_openapi_lists_auth_access_routes() {
    let doc = openapi_doc().await;

    for path in [
        "/api/auth/access-requests",
        "/api/auth/verify",
        "/api/auth/signup",
    ] {
        assert!(
            doc["paths"][path]["post"].is_object(),
            "{path} missing from OpenAPI"
        );
    }
}

#[tokio::test]
async fn ac_01_br_01_openapi_describes_every_auth_and_progress_route() {
    let doc = openapi_doc().await;

    let expected = [
        ("/api/health", "get"),
        ("/api/auth/access-requests", "post"),
        ("/api/auth/verify", "post"),
        ("/api/auth/signup", "post"),
        ("/api/auth/session", "get"),
        ("/api/auth/terms", "post"),
        ("/api/auth/logout", "post"),
        ("/api/auth/logout-all", "post"),
        ("/api/progress/sync", "post"),
        ("/api/progress/attempts", "post"),
    ];
    for (path, method) in expected {
        assert!(
            doc["paths"][path][method].is_object(),
            "{method} {path} missing from OpenAPI"
        );
    }
    assert_eq!(
        doc["components"]["securitySchemes"]["session"]["in"],
        "cookie"
    );
    assert!(doc["components"]["schemas"]["SyncBody"].is_object());
    assert!(doc["components"]["schemas"]["SyncResponse"].is_object());
}
