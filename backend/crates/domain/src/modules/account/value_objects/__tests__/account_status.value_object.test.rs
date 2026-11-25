use super::*;
use crate::modules::account::AccountError;

#[test]
fn ac_53_br_35_active_account_can_be_deactivated() {
    let next = AccountStatus::Ativa.deactivate();

    assert_eq!(next, Ok(AccountStatus::Desativada));
}

#[test]
fn ac_55_br_36_deactivated_account_reactivates() {
    let next = AccountStatus::Desativada.reactivate();

    assert_eq!(next, Ok(AccountStatus::Ativa));
}

#[test]
fn ac_58_br_37_scheduled_deletion_reactivates() {
    let next = AccountStatus::ExclusaoAgendada.reactivate();

    assert_eq!(next, Ok(AccountStatus::Ativa));
}

#[test]
fn ac_57_br_37_only_active_or_deactivated_can_schedule_deletion() {
    assert_eq!(
        AccountStatus::Ativa.schedule_deletion(),
        Ok(AccountStatus::ExclusaoAgendada)
    );
    assert_eq!(
        AccountStatus::Desativada.schedule_deletion(),
        Ok(AccountStatus::ExclusaoAgendada)
    );
    assert_eq!(
        AccountStatus::Suspensa.schedule_deletion(),
        Err(AccountError::InvalidTransition {
            from: AccountStatus::Suspensa,
            to: AccountStatus::ExclusaoAgendada
        })
    );
}

#[test]
fn br_35_suspended_cannot_reactivate() {
    let next = AccountStatus::Suspensa.reactivate();

    assert!(matches!(next, Err(AccountError::InvalidTransition { .. })));
}

#[test]
fn br_35_status_round_trips_through_text() {
    for status in [
        AccountStatus::Ativa,
        AccountStatus::Desativada,
        AccountStatus::ExclusaoAgendada,
        AccountStatus::Suspensa,
    ] {
        assert_eq!(AccountStatus::parse(status.as_str()), Ok(status));
    }
    assert_eq!(
        AccountStatus::parse("pausada"),
        Err(AccountError::UnknownStatus("pausada".into()))
    );
}
