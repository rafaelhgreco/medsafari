use super::*;
use crate::modules::auth::{MockIdGenerator, Principal};
use crate::modules::profile::{MockCrmRegistrationRepository, ProfileAppError};
use crate::shared::PortError;
use domain::modules::auth::{AccountStatus, SessionId, UserId};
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
use std::sync::Arc;

fn ids() -> MockIdGenerator {
    let mut ids = MockIdGenerator::new();
    ids.expect_uuid().returning(|| Uuid::from_u128(42));
    ids
}

#[tokio::test]
async fn ac_09_br_06_adds_second_crm_in_other_uf() {
    let mut crms = MockCrmRegistrationRepository::new();
    crms.expect_insert()
        .withf(|user, registration| {
            *user == UserId(Uuid::from_u128(1))
                && registration.number.as_str() == "222"
                && registration.uf.as_str() == "RJ"
                && registration.id == Uuid::from_u128(42)
        })
        .times(1)
        .returning(|_, _| Ok(()));

    let added = AddCrmRegistration::new(Arc::new(crms), Arc::new(ids()))
        .execute(&principal(AccountStatus::Ativa), "222", "rj")
        .await
        .unwrap();

    assert_eq!(added.uf.as_str(), "RJ");
}

#[tokio::test]
async fn br_06_duplicate_crm_is_reported() {
    let mut crms = MockCrmRegistrationRepository::new();
    crms.expect_insert()
        .returning(|_, _| Err(PortError::Conflict("crm".into())));

    let result = AddCrmRegistration::new(Arc::new(crms), Arc::new(ids()))
        .execute(&principal(AccountStatus::Ativa), "111", "SP")
        .await;

    assert!(matches!(result, Err(ProfileAppError::Duplicate)));
}

#[tokio::test]
async fn ac_09_br_06_invalid_crm_number_or_uf_is_refused() {
    let service = AddCrmRegistration::new(
        Arc::new(MockCrmRegistrationRepository::new()),
        Arc::new(ids()),
    );

    let bad_number = service
        .execute(&principal(AccountStatus::Ativa), "12.3", "SP")
        .await;
    let bad_uf = service
        .execute(&principal(AccountStatus::Ativa), "123", "XX")
        .await;

    assert!(matches!(bad_number, Err(ProfileAppError::Invalid(_))));
    assert!(matches!(bad_uf, Err(ProfileAppError::Invalid(_))));
}

#[tokio::test]
async fn br_35_add_crm_rejects_deactivated_account() {
    let service = AddCrmRegistration::new(
        Arc::new(MockCrmRegistrationRepository::new()),
        Arc::new(ids()),
    );

    let result = service
        .execute(&principal(AccountStatus::Desativada), "123", "SP")
        .await;

    assert!(matches!(result, Err(ProfileAppError::Access(_))));
}
