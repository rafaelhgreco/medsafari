use crate::test_support::{COOKIE, Ports, authed, body_of, send, versions};

use application::modules::auth::User;

use axum::{
    Router,
    http::{Method, StatusCode},
};

use domain::modules::auth::Email;

use serde_json::{Value, json};

fn app(ports: Ports) -> Router {
    crate::auth_router(ports.api())
}

#[tokio::test]
async fn ac_21_br_11_session_response_has_no_user_id() {
    let mut ports = authed(Some(versions("2", "2")));
    ports.users.expect_find_by_id().returning(|id| {
        Ok(Some(User {
            id,
            email: Email::parse("ana@exemplo.com").unwrap(),
            display_name: Some("Ana".to_string()),
        }))
    });

    let response = send(
        app(ports),
        Method::GET,
        "/api/auth/session",
        Some(COOKIE),
        None,
    )
    .await;

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        body_of(response).await,
        json!({
            "email": "ana@exemplo.com",
            "display_name": "Ana",
            "terms_pending": false,
            "current_terms": {"termos": "2", "privacidade": "2"}
        })
    );
}

#[tokio::test]
async fn ac_26_br_14_session_reports_terms_pending() {
    let mut ports = authed(Some(versions("1", "1")));
    ports.users.expect_find_by_id().returning(|id| {
        Ok(Some(User {
            id,
            email: Email::parse("ana@exemplo.com").unwrap(),
            display_name: None,
        }))
    });

    let response = send(
        app(ports),
        Method::GET,
        "/api/auth/session",
        Some(COOKIE),
        None,
    )
    .await;

    assert_eq!(response.status(), StatusCode::OK);
    let body = body_of(response).await;
    assert_eq!(body["terms_pending"], true);
    assert_eq!(body["display_name"], Value::Null);
}
