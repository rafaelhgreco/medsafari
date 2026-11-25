use super::*;
use crate::modules::auth::Principal;
use crate::modules::profile::{
    MockCrmRegistrationRepository, MockPostgraduateRepository, MockResidencyRepository,
};
use crate::modules::verification::{MockVerificationRepository, VerificationAppError};
use domain::modules::auth::{AccountStatus, SessionId, UserId};
use domain::modules::profile::{BrazilianUf, CrmNumber, CrmRegistration};
use domain::modules::verification::{
    RejectionReason, Verification, VerificationItemType, VerificationMethod, VerificationStatus,
};
use std::sync::Arc;
use time::OffsetDateTime;
use time::macros::datetime;
use uuid::Uuid;

fn principal(status: AccountStatus) -> Principal {
    Principal {
        user_id: UserId(Uuid::from_u128(1)),
        session_id: SessionId(Uuid::from_u128(2)),
        terms_pending: false,
        account_status: status,
        is_staff: false,
    }
}

fn crm() -> CrmRegistration {
    CrmRegistration::new(
        Uuid::from_u128(10),
        CrmNumber::parse("12345").unwrap(),
        BrazilianUf::parse("SP").unwrap(),
    )
}

fn service(stored: Vec<Verification>) -> ListMyVerifications {
    let mut verifications = MockVerificationRepository::new();
    verifications
        .expect_list_for_user()
        .returning(move |_| Ok(stored.clone()));
    let mut crms = MockCrmRegistrationRepository::new();
    crms.expect_list().returning(|_| Ok(vec![crm()]));
    let mut residencies = MockResidencyRepository::new();
    residencies.expect_list().returning(|_| Ok(vec![]));
    let mut postgraduates = MockPostgraduateRepository::new();
    postgraduates.expect_list().returning(|_| Ok(vec![]));
    ListMyVerifications::new(
        Arc::new(verifications),
        Arc::new(crms),
        Arc::new(residencies),
        Arc::new(postgraduates),
    )
}

fn crm_verification(at: OffsetDateTime) -> Verification {
    Verification::submit(
        Uuid::from_u128(5),
        Uuid::from_u128(1),
        VerificationItemType::Crm,
        Uuid::from_u128(10),
        VerificationMethod::CarteiraCrm,
        at,
        false,
    )
}

#[tokio::test]
async fn ac_32_br_07_list_reports_not_sent() {
    let items = service(vec![])
        .execute(&principal(AccountStatus::Ativa))
        .await
        .unwrap();

    assert!(
        items
            .iter()
            .all(|item| item.status == VerificationStatus::NaoEnviado)
    );
    let kinds: Vec<_> = items.iter().map(|item| item.item_type).collect();
    assert!(kinds.contains(&VerificationItemType::Matricula));
    assert!(kinds.contains(&VerificationItemType::Especialista));
    assert!(kinds.contains(&VerificationItemType::Crm));
}

#[tokio::test]
async fn ac_31_br_23_list_shows_rejection_reason_and_allows_resubmission() {
    let rejected = crm_verification(datetime!(2026-11-01 10:00 UTC))
        .reject(
            RejectionReason::Ilegivel,
            Uuid::nil(),
            datetime!(2026-11-02 10:00 UTC),
        )
        .unwrap();

    let items = service(vec![rejected])
        .execute(&principal(AccountStatus::Ativa))
        .await
        .unwrap();

    let crm = items
        .iter()
        .find(|i| i.item_type == VerificationItemType::Crm)
        .unwrap();
    assert_eq!(crm.status, VerificationStatus::Recusado);
    assert_eq!(crm.rejection, Some(RejectionReason::Ilegivel));
    assert!(crm.can_resubmit);
}

#[tokio::test]
async fn ac_31_br_23_the_latest_submission_wins() {
    let old = crm_verification(datetime!(2026-11-01 10:00 UTC))
        .reject(
            RejectionReason::Ilegivel,
            Uuid::nil(),
            datetime!(2026-11-02 10:00 UTC),
        )
        .unwrap();
    let new = crm_verification(datetime!(2026-11-10 10:00 UTC));

    let items = service(vec![old, new])
        .execute(&principal(AccountStatus::Ativa))
        .await
        .unwrap();

    let crm = items
        .iter()
        .find(|i| i.item_type == VerificationItemType::Crm)
        .unwrap();
    assert_eq!(crm.status, VerificationStatus::Pendente);
    assert!(!crm.can_resubmit);
}

#[tokio::test]
async fn br_35_list_rejects_deactivated_account() {
    let result = service(vec![])
        .execute(&principal(AccountStatus::Desativada))
        .await;

    assert!(matches!(result, Err(VerificationAppError::Access(_))));
}
