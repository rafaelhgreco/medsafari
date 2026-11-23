use crate::test_support::{COOKIE, Ports, authed, body_of, send, versions};

use axum::{
    Router,
    http::{Method, StatusCode},
};

use domain::modules::auth::UserId;

use serde_json::json;

use uuid::Uuid;

fn app(ports: Ports) -> Router {
    crate::auth_router(ports.api())
}

#[tokio::test]
async fn ac_27_br_14_accept_terms_returns_204_even_when_terms_are_pending() {
    let mut ports = authed(Some(versions("1", "1")));
    ports
        .users
        .expect_record_acceptances()
        .withf(|id, acceptances| *id == UserId(Uuid::from_u128(1)) && acceptances.len() == 2)
        .times(1)
        .returning(|_, _| Ok(()));

    let response = send(
        app(ports),
        Method::POST,
        "/api/auth/terms",
        Some(COOKIE),
        Some(json!({"accepted": {"termos": "2", "privacidade": "2"}})),
    )
    .await;

    assert_eq!(response.status(), StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn ac_27_br_13_accept_terms_with_old_version_is_422() {
    let ports = authed(Some(versions("1", "1")));

    let response = send(
        app(ports),
        Method::POST,
        "/api/auth/terms",
        Some(COOKIE),
        Some(json!({"accepted": {"termos": "1", "privacidade": "2"}})),
    )
    .await;

    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body_of(response).await["title"], "Terms Version Mismatch");
}

#[tokio::test]
async fn ac_27_br_14_accept_terms_without_session_is_401() {
    let response = send(
        app(Ports::new()),
        Method::POST,
        "/api/auth/terms",
        None,
        Some(json!({"accepted": {"termos": "2", "privacidade": "2"}})),
    )
    .await;

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}
