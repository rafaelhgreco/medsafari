use super::*;
use crate::modules::account::{AccountAppError, MockAccountRepository};
use crate::modules::auth::Principal;
use domain::modules::auth::{AccountStatus, SessionId, UserId};
use std::sync::Arc;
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

#[tokio::test]
async fn ac_55_br_36_reactivate_restores_active() {
    let mut accounts = MockAccountRepository::new();
    accounts
        .expect_set_status()
        .withf(|user, status, due, revoke_at| {
            *user == UserId(Uuid::from_u128(1))
                && *status == AccountStatus::Ativa
                && due.is_none()
                && revoke_at.is_none()
        })
        .times(1)
        .returning(|_, _, _, _| Ok(()));

    let result = ReactivateAccount::new(Arc::new(accounts))
        .execute(&principal(AccountStatus::Desativada))
        .await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn br_36_reactivating_an_active_account_is_refused() {
    let mut accounts = MockAccountRepository::new();
    accounts.expect_set_status().never();

    let result = ReactivateAccount::new(Arc::new(accounts))
        .execute(&principal(AccountStatus::Ativa))
        .await;

    assert!(matches!(result, Err(AccountAppError::Invalid(_))));
}

#[tokio::test]
async fn br_36_a_suspended_account_cannot_reactivate_itself() {
    let mut accounts = MockAccountRepository::new();
    accounts.expect_set_status().never();

    let result = ReactivateAccount::new(Arc::new(accounts))
        .execute(&principal(AccountStatus::Suspensa))
        .await;

    assert!(matches!(result, Err(AccountAppError::Invalid(_))));
}
