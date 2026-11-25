use crate::account_test_support::AccountPorts;
use crate::test_support::{COOKIE, body_of, send};

use axum::{
    Router,
    http::{Method, StatusCode},
};
use domain::modules::auth::AccountStatus;
use domain::modules::verification::{Verification, VerificationItemType, VerificationMethod};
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

#[tokio::test]
async fn ac_33_br_24_queue_includes_overdue_and_conflict_flags() {
    let mut ports = staff();
    ports.verifications.expect_queue().returning(|_, _| {
        Ok(vec![
            pending(VerificationItemType::Crm, 10, true),
            Verification::submit(
                Uuid::from_u128(6),
                Uuid::from_u128(2),
                VerificationItemType::Matricula,
                Uuid::from_u128(2),
                VerificationMethod::Comprovante,
                datetime!(2026-11-17 12:00 UTC),
                false,
            ),
        ])
    });

    let response = send(
        app(ports),
        Method::GET,
        "/api/staff/verifications",
        Some(COOKIE),
        None,
    )
    .await;

    assert_eq!(response.status(), StatusCode::OK);
    let body = body_of(response).await;
    assert_eq!(body[0]["id"], "00000000-0000-0000-0000-000000000005");
    assert_eq!(body[0]["item_type"], "crm");
    assert_eq!(body[0]["crm_conflict"], true);
    assert_eq!(body[0]["overdue"], false);
    assert_eq!(body[0]["submitted_at"], "2026-11-18T12:00:00Z");
    assert_eq!(body[1]["crm_conflict"], false);
}

#[tokio::test]
async fn ac_38_br_26_overdue_flag_in_queue_dto() {
    let mut ports = staff();
    ports.verifications.expect_queue().returning(|_, _| {
        Ok(vec![Verification::submit(
            Uuid::from_u128(7),
            Uuid::from_u128(1),
            VerificationItemType::Pos,
            Uuid::from_u128(12),
            VerificationMethod::Comprovante,
            datetime!(2026-10-01 12:00 UTC),
            false,
        )])
    });

    let response = send(
        app(ports),
        Method::GET,
        "/api/staff/verifications",
        Some(COOKIE),
        None,
    )
    .await;

    assert_eq!(body_of(response).await[0]["overdue"], true);
}

#[tokio::test]
async fn ac_35_br_24_queue_is_403_for_regular_user() {
    let ports = AccountPorts::new().signed_in(AccountStatus::Ativa, false);

    let response = send(
        app(ports),
        Method::GET,
        "/api/staff/verifications",
        Some(COOKIE),
        None,
    )
    .await;

    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    assert_eq!(body_of(response).await["title"], "Staff Only");
}

#[tokio::test]
async fn ac_35_br_24_queue_without_a_session_is_401() {
    let response = send(
        app(AccountPorts::new()),
        Method::GET,
        "/api/staff/verifications",
        None,
        None,
    )
    .await;

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}
