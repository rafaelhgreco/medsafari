use crate::account_test_support::AccountPorts;
use crate::test_support::{COOKIE, body_of, send};

use axum::{
    Router,
    http::{Method, StatusCode},
};
use domain::modules::auth::AccountStatus;
use serde_json::json;
use time::macros::datetime;
use uuid::Uuid;

fn app(ports: AccountPorts) -> Router {
    crate::account_router(ports.account_api())
}

fn signed_in() -> AccountPorts {
    AccountPorts::new()
        .signed_in(AccountStatus::Ativa, false)
        .silent_notifications()
}

use application::modules::notifications::{NotificationPayload, StoredNotification};
use domain::modules::notifications::NotificationKind;

#[tokio::test]
async fn ac_67_br_42_notifications_list_with_kind_payload_and_read_state() {
    let mut ports = signed_in();
    ports
        .notifications
        .expect_list()
        .withf(|_, limit| *limit == 30)
        .returning(|_, _| {
            Ok(vec![StoredNotification {
                id: Uuid::from_u128(9),
                kind: NotificationKind::VerificationDecided,
                payload: NotificationPayload::default().with("result", "aprovado"),
                created_at: datetime!(2026-11-18 11:00 UTC),
                read_at: None,
            }])
        });

    let response = send(
        app(ports),
        Method::GET,
        "/api/notifications?limit=30",
        Some(COOKIE),
        None,
    )
    .await;

    assert_eq!(response.status(), StatusCode::OK);
    let body = body_of(response).await;
    assert_eq!(body[0]["kind"], "verification_decided");
    assert_eq!(body[0]["payload"]["result"], "aprovado");
    assert_eq!(body[0]["created_at"], "2026-11-18T11:00:00Z");
    assert!(body[0]["read_at"].is_null());
}

#[tokio::test]
async fn ac_67_br_42_notifications_default_to_twenty() {
    let mut ports = signed_in();
    ports
        .notifications
        .expect_list()
        .withf(|_, limit| *limit == 20)
        .returning(|_, _| Ok(vec![]));

    let response = send(
        app(ports),
        Method::GET,
        "/api/notifications",
        Some(COOKIE),
        None,
    )
    .await;

    assert_eq!(body_of(response).await, json!([]));
}

#[tokio::test]
async fn ac_69_br_42_mark_read_returns_204_and_404_for_someone_elses() {
    let mut ports = signed_in();
    ports.notifications.expect_mark_read().times(2).returning({
        let mut first = true;
        move |_, _, _| {
            let found = first;
            first = false;
            Ok(found)
        }
    });
    let app = app(ports);
    let uri = "/api/notifications/00000000-0000-0000-0000-000000000009/read";

    let read = send(app.clone(), Method::POST, uri, Some(COOKIE), None).await;
    let missing = send(app, Method::POST, uri, Some(COOKIE), None).await;

    assert_eq!(read.status(), StatusCode::NO_CONTENT);
    assert_eq!(missing.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn br_35_notifications_are_403_for_a_deactivated_account() {
    let ports = AccountPorts::new().signed_in(AccountStatus::Desativada, false);

    let response = send(
        app(ports),
        Method::GET,
        "/api/notifications",
        Some(COOKIE),
        None,
    )
    .await;

    assert_eq!(response.status(), StatusCode::FORBIDDEN);
}
