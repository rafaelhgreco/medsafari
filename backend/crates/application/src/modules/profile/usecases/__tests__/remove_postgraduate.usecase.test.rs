use super::*;
use crate::modules::auth::Principal;
use crate::modules::profile::{MockPostgraduateRepository, ProfileAppError};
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

#[tokio::test]
async fn br_06_removing_an_unknown_postgraduate_is_not_found() {
    let mut postgraduates = MockPostgraduateRepository::new();
    postgraduates.expect_delete().returning(|_, _| Ok(false));

    let result = RemovePostgraduate::new(Arc::new(postgraduates))
        .execute(&principal(AccountStatus::Ativa), Uuid::from_u128(9))
        .await;

    assert!(matches!(result, Err(ProfileAppError::NotFound)));
}
