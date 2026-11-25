use crate::account_test_support::AccountPorts;
use crate::test_support::{COOKIE, body_of, send};

use application::modules::verification::StoredVerification;
use axum::{
    Router,
    http::{Method, StatusCode, header},
};
use domain::modules::auth::AccountStatus;
use domain::modules::verification::{Verification, VerificationItemType, VerificationMethod};
use serde_json::json;
use time::macros::datetime;
use uuid::Uuid;

fn app(ports: AccountPorts) -> Router {
    crate::staff_router(ports.staff_api())
}

fn staff() -> AccountPorts {
    AccountPorts::new()
        .signed_in(AccountStatus::Ativa, true)
        .silent_notifications()
}

fn pending(item_type: VerificationItemType, item_id: u128, conflict: bool) -> Verification {
    Verification::submit(
        Uuid::from_u128(5),
        Uuid::from_u128(1),
        item_type,
        Uuid::from_u128(item_id),
        VerificationMethod::CarteiraCrm,
        datetime!(2026-11-18 12:00 UTC),
        conflict,
    )
}

fn stored(verification: Verification) -> StoredVerification {
    StoredVerification {
        verification,
        file_key: Some("evidence-5".into()),
        issued_at: None,
        evidence_delete_at: None,
    }
}

#[tokio::test]
async fn ac_33_br_24_review_shows_the_request_profile_and_crm() {
    let mut ports = staff();
    ports
        .verifications
        .expect_find()
        .returning(|_| Ok(Some(stored(pending(VerificationItemType::Crm, 10, false)))));
    ports.profiles.expect_find().returning(|_| Ok(None));
    ports.crms.expect_list().returning(|_| {
        Ok(vec![domain::modules::profile::CrmRegistration::new(
            Uuid::from_u128(10),
            domain::modules::profile::CrmNumber::parse("12345").unwrap(),
            domain::modules::profile::BrazilianUf::parse("SP").unwrap(),
        )])
    });

    let response = send(
        app(ports),
        Method::GET,
        "/api/staff/verifications/00000000-0000-0000-0000-000000000005",
        Some(COOKIE),
        None,
    )
    .await;

    assert_eq!(response.status(), StatusCode::OK);
    let body = body_of(response).await;
    assert_eq!(body["verification"]["status"], "pendente");
    assert_eq!(
        body["verification"]["user_id"],
        "00000000-0000-0000-0000-000000000001"
    );
    assert_eq!(body["crm_registration"]["number"], "12345");
    assert_eq!(body["has_file"], true);
    assert!(body["profile"].is_null());
}

#[tokio::test]
async fn ac_33_br_24_review_of_an_unknown_request_is_404() {
    let mut ports = staff();
    ports.verifications.expect_find().returning(|_| Ok(None));

    let response = send(
        app(ports),
        Method::GET,
        "/api/staff/verifications/00000000-0000-0000-0000-000000000005",
        Some(COOKIE),
        None,
    )
    .await;

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn ac_30_br_22_staff_downloads_the_file_with_safe_headers() {
    let mut ports = staff();
    ports
        .verifications
        .expect_find()
        .returning(|_| Ok(Some(stored(pending(VerificationItemType::Crm, 10, false)))));
    ports
        .storage
        .expect_get()
        .returning(|_| Ok(Some(b"%PDF-1.7 comprovante".to_vec())));

    let response = send(
        app(ports),
        Method::GET,
        "/api/staff/verifications/00000000-0000-0000-0000-000000000005/file",
        Some(COOKIE),
        None,
    )
    .await;

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response.headers().get(header::CONTENT_TYPE).unwrap(),
        "application/pdf"
    );
    assert_eq!(
        response.headers().get(header::CACHE_CONTROL).unwrap(),
        "private, no-store"
    );
    assert_eq!(
        response.headers().get("x-content-type-options").unwrap(),
        "nosniff"
    );
}

#[tokio::test]
async fn ac_30_br_22_the_file_is_403_for_regular_users_and_404_once_purged() {
    let regular = AccountPorts::new().signed_in(AccountStatus::Ativa, false);
    let forbidden = send(
        app(regular),
        Method::GET,
        "/api/staff/verifications/00000000-0000-0000-0000-000000000005/file",
        Some(COOKIE),
        None,
    )
    .await;

    let mut ports = staff();
    ports.verifications.expect_find().returning(|_| {
        Ok(Some(StoredVerification {
            file_key: None,
            ..stored(pending(VerificationItemType::Crm, 10, false))
        }))
    });
    let purged = send(
        app(ports),
        Method::GET,
        "/api/staff/verifications/00000000-0000-0000-0000-000000000005/file",
        Some(COOKIE),
        None,
    )
    .await;

    assert_eq!(forbidden.status(), StatusCode::FORBIDDEN);
    assert_eq!(purged.status(), StatusCode::NOT_FOUND);
    let _ = json!({});
}
