use crate::account_test_support::AccountPorts;
use crate::test_support::{COOKIE, body_of, send};

use application::modules::verification::StoredVerification;
use axum::{
    Router,
    http::{Method, StatusCode},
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

use application::modules::profile::StoredProfile;
use domain::modules::profile::{
    AcademicYear, BrazilianUf, CrmNumber, CrmRegistration, FullName, Profile,
};

const APPROVE: &str = "/api/staff/verifications/00000000-0000-0000-0000-000000000005/approve";
const REJECT: &str = "/api/staff/verifications/00000000-0000-0000-0000-000000000005/reject";
const REVOKE: &str = "/api/staff/verifications/00000000-0000-0000-0000-000000000005/revoke";

fn ready_crm(conflict: bool) -> AccountPorts {
    let mut ports = staff();
    ports.verifications.expect_find().returning(move |_| {
        Ok(Some(stored(pending(
            VerificationItemType::Crm,
            10,
            conflict,
        ))))
    });
    ports.crms.expect_list().returning(|_| {
        Ok(vec![CrmRegistration::new(
            Uuid::from_u128(10),
            CrmNumber::parse("12345").unwrap(),
            BrazilianUf::parse("SP").unwrap(),
        )])
    });
    ports.profiles.expect_find().returning(|_| {
        Ok(Some(StoredProfile {
            profile: Profile {
                full_name: Some(FullName::parse("Ana Souza").unwrap()),
                graduation_year: Some(AcademicYear::parse(2020).unwrap()),
                ..Profile::default()
            },
            full_name_locked: false,
        }))
    });
    ports
        .verifications
        .expect_crm_verified_elsewhere()
        .returning(|_, _, _| Ok(false));
    ports
}

fn approve_body() -> serde_json::Value {
    json!({"registry_name": "Ana Souza", "observed_status": "ativa", "rqe_specialties": ["Cardiologia"]})
}

#[tokio::test]
async fn ac_34_br_24_approve_returns_204() {
    let mut ports = ready_crm(false);
    ports
        .verifications
        .expect_save_decision()
        .times(1)
        .returning(|_, _| Ok(()));
    ports
        .profiles
        .expect_lock_full_name()
        .times(1)
        .returning(|_| Ok(()));
    ports.badges.expect_insert().times(2).returning(|_| Ok(()));

    let response = send(
        app(ports),
        Method::POST,
        APPROVE,
        Some(COOKIE),
        Some(approve_body()),
    )
    .await;

    assert_eq!(response.status(), StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn ac_19_br_15_approve_with_conflict_is_409() {
    let mut ports = ready_crm(true);
    ports.verifications.expect_save_decision().never();

    let response = send(
        app(ports),
        Method::POST,
        APPROVE,
        Some(COOKIE),
        Some(approve_body()),
    )
    .await;

    assert_eq!(response.status(), StatusCode::CONFLICT);
    assert_eq!(body_of(response).await["title"], "CRM Conflict");
}

#[tokio::test]
async fn ac_20_br_16_approve_with_name_mismatch_is_422() {
    let mut ports = ready_crm(false);
    ports.verifications.expect_save_decision().never();
    let mut body = approve_body();
    body["registry_name"] = json!("Maria Lima");

    let response = send(app(ports), Method::POST, APPROVE, Some(COOKIE), Some(body)).await;

    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body_of(response).await["title"], "Name Mismatch");
}

#[tokio::test]
async fn ac_16_br_14_approve_with_non_active_status_is_422() {
    let mut ports = ready_crm(false);
    ports.verifications.expect_save_decision().never();
    let mut body = approve_body();
    body["observed_status"] = json!("cassada");

    let response = send(app(ports), Method::POST, APPROVE, Some(COOKIE), Some(body)).await;

    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body_of(response).await["title"], "CRM Not Active");
}

#[tokio::test]
async fn ac_37_br_25_approve_without_the_cfm_result_keeps_the_request_pending_with_409() {
    let mut ports = ready_crm(false);
    ports.verifications.expect_save_decision().never();

    let response = send(
        app(ports),
        Method::POST,
        APPROVE,
        Some(COOKIE),
        Some(json!({})),
    )
    .await;

    assert_eq!(response.status(), StatusCode::CONFLICT);
    assert_eq!(body_of(response).await["title"], "Source Unavailable");
}

#[tokio::test]
async fn ac_34_br_24_approving_twice_is_409() {
    let mut ports = staff();
    ports.verifications.expect_find().returning(|_| {
        Ok(Some(stored(
            pending(VerificationItemType::Crm, 10, false)
                .approve(Uuid::from_u128(100), datetime!(2026-11-19 12:00 UTC))
                .unwrap(),
        )))
    });

    let response = send(
        app(ports),
        Method::POST,
        APPROVE,
        Some(COOKIE),
        Some(approve_body()),
    )
    .await;

    assert_eq!(response.status(), StatusCode::CONFLICT);
    assert_eq!(body_of(response).await["title"], "Already Decided");
}

#[tokio::test]
async fn ac_36_br_23_reject_returns_204_and_stores_the_reason() {
    let mut ports = staff();
    ports
        .verifications
        .expect_find()
        .returning(|_| Ok(Some(stored(pending(VerificationItemType::Crm, 10, false)))));
    ports
        .verifications
        .expect_save_decision()
        .withf(|v, _| v.rejection.map(|r| r.as_str()) == Some("ilegivel"))
        .times(1)
        .returning(|_, _| Ok(()));

    let response = send(
        app(ports),
        Method::POST,
        REJECT,
        Some(COOKIE),
        Some(json!({"reason": "ilegivel"})),
    )
    .await;

    assert_eq!(response.status(), StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn ac_36_br_23_reject_without_a_valid_reason_is_422() {
    for body in [
        json!({}),
        json!({"reason": ""}),
        json!({"reason": "porque sim"}),
    ] {
        let response = send(app(staff()), Method::POST, REJECT, Some(COOKIE), Some(body)).await;

        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    }
}

#[tokio::test]
async fn ac_43_br_27_revoke_returns_204() {
    let mut ports = staff();
    ports.verifications.expect_find().returning(|_| {
        Ok(Some(stored(
            pending(VerificationItemType::Crm, 10, false)
                .approve(Uuid::from_u128(100), datetime!(2026-11-19 12:00 UTC))
                .unwrap(),
        )))
    });
    ports
        .verifications
        .expect_save_decision()
        .times(1)
        .returning(|_, _| Ok(()));
    ports
        .badges
        .expect_revoke_for_verification()
        .times(1)
        .returning(|_, _| Ok(1));

    let response = send(
        app(ports),
        Method::POST,
        REVOKE,
        Some(COOKIE),
        Some(json!({"reason": "situação cancelada", "observed_status": "cancelada"})),
    )
    .await;

    assert_eq!(response.status(), StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn ac_43_br_27_revoke_without_a_reason_is_422() {
    let mut ports = staff();
    ports.verifications.expect_find().returning(|_| {
        Ok(Some(stored(
            pending(VerificationItemType::Crm, 10, false)
                .approve(Uuid::from_u128(100), datetime!(2026-11-19 12:00 UTC))
                .unwrap(),
        )))
    });

    let response = send(
        app(ports),
        Method::POST,
        REVOKE,
        Some(COOKIE),
        Some(json!({"reason": "  "})),
    )
    .await;

    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn ac_35_br_24_decisions_are_403_for_regular_users() {
    for (path, body) in [
        (APPROVE, approve_body()),
        (REJECT, json!({"reason": "outro"})),
        (REVOKE, json!({"reason": "x"})),
    ] {
        let ports = AccountPorts::new().signed_in(AccountStatus::Ativa, false);
        let response = send(app(ports), Method::POST, path, Some(COOKIE), Some(body)).await;

        assert_eq!(response.status(), StatusCode::FORBIDDEN);
    }
}
