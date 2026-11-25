use crate::account_test_support::AccountPorts;
use crate::test_support::{COOKIE, body_of, send};

use axum::{
    Router,
    http::{Method, StatusCode},
};
use domain::modules::auth::AccountStatus;
use serde_json::json;
use uuid::Uuid;

fn app(ports: AccountPorts) -> Router {
    crate::account_router(ports.account_api())
}

fn signed_in() -> AccountPorts {
    AccountPorts::new().signed_in(AccountStatus::Ativa, false)
}

use domain::modules::badges::{Badge, BadgeType};
use time::macros::datetime;

fn badge(kind: BadgeType, detail: Option<&str>) -> Badge {
    Badge {
        id: Uuid::nil(),
        kind,
        detail: detail.map(str::to_string),
        verification_id: Uuid::nil(),
        valid_until: None,
        revoked_at: None,
    }
}

#[tokio::test]
async fn ac_39_br_08_get_badges_empty() {
    let mut ports = signed_in();
    ports
        .badges
        .expect_list_active()
        .returning(|_, _| Ok(vec![]));

    let response = send(app(ports), Method::GET, "/api/badges", Some(COOKIE), None).await;

    assert_eq!(response.status(), StatusCode::OK);
    let body = body_of(response).await;
    assert_eq!(body["badges"], json!([]));
    assert_eq!(body["primary"], serde_json::Value::Null);
}

#[tokio::test]
async fn ac_40_br_10_get_badges_includes_primary_and_every_active_badge() {
    let mut ports = signed_in();
    ports.badges.expect_list_active().returning(|_, _| {
        let mut student = badge(BadgeType::Estudante, None);
        student.valid_until = Some(datetime!(2027-12-31 23:59:59 UTC));
        Ok(vec![
            badge(BadgeType::Especialista, Some("Cardiologia")),
            badge(BadgeType::Mestre, None),
            student,
        ])
    });

    let response = send(app(ports), Method::GET, "/api/badges", Some(COOKIE), None).await;

    let body = body_of(response).await;
    assert_eq!(body["primary"], "mestre");
    assert_eq!(body["badges"].as_array().unwrap().len(), 3);
    assert_eq!(body["badges"][0]["kind"], "especialista");
    assert_eq!(body["badges"][0]["detail"], "Cardiologia");
    assert_eq!(body["badges"][2]["valid_until"], "2027-12-31T23:59:59Z");
}

#[tokio::test]
async fn br_35_get_badges_for_a_deactivated_account_is_403() {
    let ports = AccountPorts::new().signed_in(AccountStatus::Desativada, false);

    let response = send(app(ports), Method::GET, "/api/badges", Some(COOKIE), None).await;

    assert_eq!(response.status(), StatusCode::FORBIDDEN);
}
