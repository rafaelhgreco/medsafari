use crate::account_test_support::AccountPorts;
use crate::test_support::{COOKIE, body_of, send};

use axum::{
    Router,
    http::{Method, StatusCode, header},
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

use application::modules::account::StoredExport;
use domain::modules::auth::UserId;
use time::Duration;

const NOW_PLUS_3: time::OffsetDateTime = datetime!(2026-11-21 12:00 UTC);

fn export(owner: u128, expires_at: time::OffsetDateTime) -> StoredExport {
    StoredExport {
        id: Uuid::from_u128(9),
        user_id: UserId(Uuid::from_u128(owner)),
        file_key: "export-9".into(),
        expires_at,
    }
}

const DOWNLOAD: &str = "/api/account/exports/00000000-0000-0000-0000-000000000009/download";

#[tokio::test]
async fn ac_63_br_41_export_returns_202_with_the_id() {
    let mut ports = signed_in();
    ports
        .exports
        .expect_last_requested_at()
        .returning(|_| Ok(None));
    ports
        .exports
        .expect_build_document()
        .returning(|_, _| Ok(b"{}".to_vec()));
    ports.exports.expect_insert().times(1).returning(|_| Ok(()));
    ports
        .storage
        .expect_put()
        .times(1)
        .returning(|_, _, _| Ok(()));

    let response = send(
        app(ports),
        Method::POST,
        "/api/account/exports",
        Some(COOKIE),
        None,
    )
    .await;

    assert_eq!(response.status(), StatusCode::ACCEPTED);
    assert_eq!(
        body_of(response).await["id"],
        "00000000-0000-0000-0000-00000000002a"
    );
}

#[tokio::test]
async fn ac_65_br_41_second_export_is_429() {
    let mut ports = signed_in();
    ports
        .exports
        .expect_last_requested_at()
        .returning(|_| Ok(Some(datetime!(2026-11-18 11:00 UTC))));

    let response = send(
        app(ports),
        Method::POST,
        "/api/account/exports",
        Some(COOKIE),
        None,
    )
    .await;

    assert_eq!(response.status(), StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(body_of(response).await["title"], "Too Soon");
}

#[tokio::test]
async fn ac_64_br_41_download_returns_the_json_file_to_its_owner() {
    let mut ports = signed_in();
    ports
        .exports
        .expect_find()
        .returning(|_| Ok(Some(export(1, NOW_PLUS_3 + Duration::days(7)))));
    ports
        .storage
        .expect_get()
        .returning(|_| Ok(Some(b"{\"conta\":{}}".to_vec())));

    let response = send(app(ports), Method::GET, DOWNLOAD, Some(COOKIE), None).await;

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response.headers().get(header::CONTENT_TYPE).unwrap(),
        "application/json"
    );
    assert_eq!(
        response.headers().get(header::CACHE_CONTROL).unwrap(),
        "private, no-store"
    );
    assert!(
        response
            .headers()
            .get(header::CONTENT_DISPOSITION)
            .unwrap()
            .to_str()
            .unwrap()
            .starts_with("attachment")
    );
    assert_eq!(body_of(response).await, json!({"conta": {}}));
}

#[tokio::test]
async fn ac_64_br_41_download_without_session_is_401() {
    let response = send(app(AccountPorts::new()), Method::GET, DOWNLOAD, None, None).await;

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn ac_64_br_41_download_of_another_account_is_404() {
    let mut ports = signed_in();
    ports
        .exports
        .expect_find()
        .returning(|_| Ok(Some(export(999, NOW_PLUS_3 + Duration::days(7)))));

    let response = send(app(ports), Method::GET, DOWNLOAD, Some(COOKIE), None).await;

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn ac_66_br_41_expired_download_is_404() {
    let mut ports = signed_in();
    ports
        .exports
        .expect_find()
        .returning(|_| Ok(Some(export(1, datetime!(2026-11-10 12:00 UTC)))));

    let response = send(app(ports), Method::GET, DOWNLOAD, Some(COOKIE), None).await;

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}
