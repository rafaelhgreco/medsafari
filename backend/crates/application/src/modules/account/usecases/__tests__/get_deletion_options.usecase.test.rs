use super::*;
use crate::modules::account::AccountAppError;
use crate::modules::auth::Principal;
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

#[tokio::test]
async fn ac_62_br_40_deletion_options_include_export_and_deactivate() {
    let options = GetDeletionOptions::new()
        .execute(&principal(AccountStatus::Ativa))
        .unwrap();

    assert!(options.export);
    assert!(options.deactivate);
    assert!(options.my_questions);
}

#[tokio::test]
async fn br_40_deletion_options_reject_deactivated_account() {
    let result = GetDeletionOptions::new().execute(&principal(AccountStatus::Desativada));

    assert!(matches!(result, Err(AccountAppError::Access(_))));
}
