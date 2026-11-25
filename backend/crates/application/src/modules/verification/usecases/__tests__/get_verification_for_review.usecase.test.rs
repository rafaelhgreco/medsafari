use crate::modules::auth::Principal;
use crate::modules::profile::{
    MockCrmRegistrationRepository, MockProfileRepository, StoredProfile,
};
use crate::modules::verification::{
    DecisionError, MockFileStorage, MockVerificationRepository, StoredVerification,
};
use domain::modules::auth::{AccountStatus, SessionId, UserId};
use domain::modules::profile::{BrazilianUf, CrmNumber, CrmRegistration, Profile};
use domain::modules::verification::{Verification, VerificationItemType, VerificationMethod};
use std::sync::Arc;
use time::macros::datetime;
use uuid::Uuid;

const OWNER: u128 = 1;
const STAFF: u128 = 100;

fn principal(is_staff: bool) -> Principal {
    Principal {
        user_id: UserId(Uuid::from_u128(if is_staff { STAFF } else { OWNER })),
        session_id: SessionId(Uuid::from_u128(2)),
        terms_pending: false,
        account_status: AccountStatus::Ativa,
        is_staff,
    }
}

fn pending(item_type: VerificationItemType, item_id: u128) -> Verification {
    Verification::submit(
        Uuid::from_u128(5),
        Uuid::from_u128(OWNER),
        item_type,
        Uuid::from_u128(item_id),
        VerificationMethod::Comprovante,
        datetime!(2026-11-20 10:00 UTC),
        false,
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

use crate::modules::verification::GetVerificationForReview;

const PDF: &[u8] = b"%PDF-1.7 comprovante";

fn service(storage: MockFileStorage) -> GetVerificationForReview {
    let mut verifications = MockVerificationRepository::new();
    verifications
        .expect_find()
        .returning(|_| Ok(Some(stored(pending(VerificationItemType::Crm, 10)))));
    let mut profiles = MockProfileRepository::new();
    profiles.expect_find().returning(|_| {
        Ok(Some(StoredProfile {
            profile: Profile::default(),
            full_name_locked: false,
        }))
    });
    let mut crms = MockCrmRegistrationRepository::new();
    crms.expect_list().returning(|_| {
        Ok(vec![CrmRegistration::new(
            Uuid::from_u128(10),
            CrmNumber::parse("12345").unwrap(),
            BrazilianUf::parse("SP").unwrap(),
        )])
    });
    GetVerificationForReview::new(
        Arc::new(verifications),
        Arc::new(profiles),
        Arc::new(crms),
        Arc::new(storage),
    )
}

#[tokio::test]
async fn ac_33_br_24_review_shows_profile_and_crm_next_to_the_request() {
    let view = service(MockFileStorage::new())
        .execute(&principal(true), Uuid::from_u128(5))
        .await
        .unwrap();

    assert_eq!(view.verification.id, Uuid::from_u128(5));
    assert_eq!(
        view.crm_registration
            .as_ref()
            .map(|crm| crm.number.as_str()),
        Some("12345")
    );
    assert!(view.profile.is_some());
}

#[tokio::test]
async fn ac_30_br_22_the_file_is_read_only_by_staff() {
    let mut storage = MockFileStorage::new();
    storage.expect_get().never();

    let result = service(storage)
        .file(&principal(false), Uuid::from_u128(5))
        .await;

    assert!(matches!(result, Err(DecisionError::Access(_))));
}

#[tokio::test]
async fn ac_30_br_22_staff_reads_the_file_with_its_content_type() {
    let mut storage = MockFileStorage::new();
    storage
        .expect_get()
        .withf(|key| key == "evidence-5")
        .returning(|_| Ok(Some(PDF.to_vec())));

    let file = service(storage)
        .file(&principal(true), Uuid::from_u128(5))
        .await
        .unwrap();

    assert_eq!(file.content_type, "application/pdf");
    assert_eq!(file.bytes, PDF);
}

#[tokio::test]
async fn ac_29_br_22_a_purged_file_is_not_found() {
    let mut storage = MockFileStorage::new();
    storage.expect_get().returning(|_| Ok(None));

    let result = service(storage)
        .file(&principal(true), Uuid::from_u128(5))
        .await;

    assert!(matches!(result, Err(DecisionError::NotFound)));
}
