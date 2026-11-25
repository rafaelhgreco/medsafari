use crate::test_support::{COOKIE, Ports, authed, body_of, record, send, versions};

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
            "account_status": "ativa",
            "is_staff": false,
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

#[tokio::test]
async fn ac_48_br_30_session_returns_account_status_and_staff_flag() {
    let mut ports = authed(Some(versions("2", "2")));
    ports.sessions = {
        let mut sessions = application::modules::auth::MockSessionRepository::new();
        sessions.expect_find_active().returning(|_, _| {
            let mut stored = record();
            stored.account_status = domain::modules::auth::AccountStatus::Desativada;
            stored.is_staff = true;
            Ok(Some(stored))
        });
        sessions.expect_touch().returning(|_, _, _| Ok(()));
        sessions
    };
    ports.users.expect_find_by_id().returning(|_| {
        Ok(Some(application::modules::auth::User {
            id: domain::modules::auth::UserId(uuid::Uuid::from_u128(1)),
            email: domain::modules::auth::Email::parse("ana@exemplo.com").unwrap(),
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
    assert_eq!(body["account_status"], "desativada");
    assert_eq!(body["is_staff"], true);
}
