use super::*;
use crate::modules::auth::{MockIdGenerator, Principal};
use crate::modules::profile::{MockResidencyRepository, MockSpecialtyRepository, ProfileAppError};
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

fn input() -> AddResidencyInput {
    AddResidencyInput {
        specialty_id: Uuid::from_u128(5),
        institution: "Hospital X".into(),
        start_year: 2024,
        end_year: Some(2027),
        status: "em_curso".into(),
    }
}

fn service(
    specialties: MockSpecialtyRepository,
    residencies: MockResidencyRepository,
) -> AddResidency {
    let mut ids = MockIdGenerator::new();
    ids.expect_uuid().returning(|| Uuid::from_u128(42));
    AddResidency::new(Arc::new(residencies), Arc::new(specialties), Arc::new(ids))
}

#[tokio::test]
async fn br_06_adds_residency_with_a_known_specialty() {
    let mut specialties = MockSpecialtyRepository::new();
    specialties.expect_exists().returning(|_| Ok(true));
    let mut residencies = MockResidencyRepository::new();
    residencies
        .expect_insert()
        .times(1)
        .returning(|_, _| Ok(()));

    let added = service(specialties, residencies)
        .execute(&principal(AccountStatus::Ativa), input())
        .await
        .unwrap();

    assert_eq!(added.id, Uuid::from_u128(42));
}

#[tokio::test]
async fn br_06_unknown_specialty_is_refused() {
    let mut specialties = MockSpecialtyRepository::new();
    specialties.expect_exists().returning(|_| Ok(false));

    let result = service(specialties, MockResidencyRepository::new())
        .execute(&principal(AccountStatus::Ativa), input())
        .await;

    assert!(matches!(result, Err(ProfileAppError::UnknownReference)));
}

#[tokio::test]
async fn br_06_end_year_before_start_year_is_refused() {
    let mut specialties = MockSpecialtyRepository::new();
    specialties.expect_exists().returning(|_| Ok(true));
    let data = AddResidencyInput {
        end_year: Some(2020),
        ..input()
    };

    let result = service(specialties, MockResidencyRepository::new())
        .execute(&principal(AccountStatus::Ativa), data)
        .await;

    assert!(matches!(result, Err(ProfileAppError::Invalid(_))));
}
