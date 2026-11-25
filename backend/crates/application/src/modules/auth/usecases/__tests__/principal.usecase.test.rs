use super::*;
use domain::modules::auth::{AccountStatus, SessionId, UserId};
use uuid::Uuid;

fn principal(account_status: AccountStatus, is_staff: bool) -> Principal {
    Principal {
        user_id: UserId(Uuid::from_u128(1)),
        session_id: SessionId(Uuid::from_u128(2)),
        terms_pending: false,
        account_status,
        is_staff,
    }
}

#[test]
fn ac_35_br_24_require_staff_rejects_regular_principal() {
    let result = principal(AccountStatus::Ativa, false).require_staff();

    assert_eq!(result, Err(AccessError::NotStaff));
}

#[test]
fn ac_34_br_24_require_staff_accepts_staff() {
    assert_eq!(
        principal(AccountStatus::Ativa, true).require_staff(),
        Ok(())
    );
}

#[test]
fn br_35_require_active_rejects_deactivated_and_scheduled_and_suspended() {
    for status in [
        AccountStatus::Desativada,
        AccountStatus::ExclusaoAgendada,
        AccountStatus::Suspensa,
    ] {
        assert_eq!(
            principal(status, false).require_active(),
            Err(AccessError::AccountNotActive)
        );
    }
}

#[test]
fn br_35_require_active_accepts_active() {
    assert_eq!(
        principal(AccountStatus::Ativa, false).require_active(),
        Ok(())
    );
}
