use super::*;
use crate::modules::auth::Principal;
use crate::modules::profile::{MockSpecialtyRepository, ProfileAppError};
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
use crate::modules::profile::Specialty;
use std::sync::Arc;

#[tokio::test]
async fn br_06_lists_specialties() {
    let mut specialties = MockSpecialtyRepository::new();
    specialties.expect_list().returning(|| {
        Ok(vec![Specialty {
            id: Uuid::nil(),
            name: "Cardiologia".into(),
        }])
    });

    let found = ListSpecialties::new(Arc::new(specialties))
        .execute(&principal(AccountStatus::Ativa))
        .await
        .unwrap();

    assert_eq!(found[0].name, "Cardiologia");
}

#[tokio::test]
async fn br_35_listing_specialties_rejects_deactivated_account() {
    let result = ListSpecialties::new(Arc::new(MockSpecialtyRepository::new()))
        .execute(&principal(AccountStatus::Desativada))
        .await;

    assert!(matches!(result, Err(ProfileAppError::Access(_))));
}
