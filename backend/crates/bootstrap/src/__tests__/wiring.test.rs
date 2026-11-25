use super::*;

use axum::{
    body::Body,
    http::{Request, StatusCode},
};

use http_body_util::BodyExt;

use tower::ServiceExt;

/// Configuração de teste: o pool é preguiçoso, então nenhum teste daqui precisa de banco.
fn test_router() -> axum::Router {
    let config = Config::from_lookup(|key| {
        match key {
            "DATABASE_URL" => Some("postgres://u:p@127.0.0.1:1/none"),
            "AUTH_SECRET" => Some("0123456789abcdef0123456789abcdef"),
            "TERMS_VERSION" => Some("2"),
            "PRIVACY_VERSION" => Some("2"),
            "PUBLIC_DISPLAY_TERMS_VERSION" => Some("2"),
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

#[tokio::test]
async fn br_35_router_requires_session_on_the_account_and_staff_routes() {
    for (method, uri) in [
        ("GET", "/api/profile"),
        ("PUT", "/api/profile"),
        ("GET", "/api/badges"),
        ("GET", "/api/verifications"),
        ("POST", "/api/verifications/institutional-email"),
        ("GET", "/api/privacy/preview"),
        ("POST", "/api/account/deactivate"),
        ("GET", "/api/notifications"),
        ("GET", "/api/reference/universities"),
        ("GET", "/api/staff/verifications"),
        ("GET", "/api/staff/domain-requests"),
        (
            "POST",
            "/api/staff/users/00000000-0000-0000-0000-000000000001/fraud",
        ),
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
async fn ac_47_br_30_the_public_author_route_exists_and_needs_no_session() {
    let request = Request::builder()
        .uri("/api/authors/isto-nao-e-um-uuid")
        .body(Body::empty())
        .unwrap();

    let response = test_router().oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn br_35_the_openapi_document_lists_the_account_staff_and_public_routes() {
    let request = Request::builder()
        .uri("/api-docs/openapi.json")
        .body(Body::empty())
        .unwrap();

    let response = test_router().oneshot(request).await.unwrap();

    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    for (path, method) in [
        ("/api/profile", "put"),
        ("/api/verifications", "post"),
        ("/api/privacy/display-mode", "put"),
        ("/api/authors/{public_id}", "get"),
        ("/api/account/exports/{id}/download", "get"),
        ("/api/notifications/{id}/read", "post"),
        ("/api/staff/verifications/{id}/approve", "post"),
        ("/api/staff/users/{user_id}/fraud", "post"),
    ] {
        assert!(json["paths"][path][method].is_object(), "{method} {path}");
    }
}
