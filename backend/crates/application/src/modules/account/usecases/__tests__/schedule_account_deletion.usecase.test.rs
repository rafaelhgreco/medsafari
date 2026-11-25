use super::*;
use crate::AuthSettings;
use crate::modules::account::{AccountAppError, MockAccountRepository};
use crate::modules::auth::{MockUserRepository, Principal, User};
use crate::modules::notifications::{
    DispatchNotification, MockAccountMailer, MockNotificationRepository,
};
use crate::shared::MockClock;
use domain::modules::auth::{AccountStatus, Email, SessionId, UserId};
use domain::modules::notifications::NotificationKind;
use std::sync::Arc;
use time::macros::datetime;
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

const NOW: OffsetDateTime = datetime!(2026-11-25 10:00 UTC);

fn principal(status: AccountStatus) -> Principal {
    Principal {
        user_id: UserId(Uuid::from_u128(1)),
        session_id: SessionId(Uuid::from_u128(2)),
        terms_pending: false,
        account_status: status,
        is_staff: false,
    }
}

fn clock() -> Arc<MockClock> {
    let mut clock = MockClock::new();
    clock.expect_now().returning(|| NOW);
    Arc::new(clock)
}

fn users() -> Arc<MockUserRepository> {
    let mut users = MockUserRepository::new();
    users.expect_find_by_id().returning(|_| {
        Ok(Some(User {
            id: UserId(Uuid::from_u128(1)),
            email: Email::parse("ana@exemplo.com").unwrap(),
            display_name: None,
        }))
    });
    Arc::new(users)
}

fn dispatch(
    notifications: MockNotificationRepository,
    mailer: MockAccountMailer,
) -> Arc<DispatchNotification> {
    Arc::new(DispatchNotification::new(
        Arc::new(notifications),
        Arc::new(mailer),
        clock(),
    ))
}

fn silent_dispatch() -> Arc<DispatchNotification> {
    let mut notifications = MockNotificationRepository::new();
    notifications.expect_insert().returning(|_| Ok(()));
    let mut mailer = MockAccountMailer::new();
    mailer.expect_send().returning(|_, _, _| Ok(()));
    dispatch(notifications, mailer)
}

fn service(
    accounts: MockAccountRepository,
    dispatch: Arc<DispatchNotification>,
) -> ScheduleAccountDeletion {
    ScheduleAccountDeletion::new(
        Arc::new(accounts),
        users(),
        dispatch,
        clock(),
        AuthSettings::default(),
    )
}

#[tokio::test]
async fn ac_56_br_37_wrong_confirmation_email_does_not_schedule() {
    let mut accounts = MockAccountRepository::new();
    accounts.expect_set_status().never();

    let result = service(accounts, silent_dispatch())
        .execute(&principal(AccountStatus::Ativa), "outra@exemplo.com")
        .await;

    assert!(matches!(result, Err(AccountAppError::EmailMismatch)));
}

#[tokio::test]
async fn ac_57_br_37_schedule_sets_due_date_and_notifies() {
    let due = NOW + Duration::days(30);
    let mut accounts = MockAccountRepository::new();
    accounts
        .expect_set_status()
        .withf(move |_, status, deadline, revoke_at| {
            *status == AccountStatus::ExclusaoAgendada
                && *deadline == Some(due)
                && *revoke_at == Some(NOW)
        })
        .times(1)
        .returning(|_, _, _, _| Ok(()));
    let mut mailer = MockAccountMailer::new();
    mailer
        .expect_send()
        .withf(|_, kind, payload| {
            *kind == NotificationKind::DeletionScheduled
                && payload.get("due_date") == Some("2026-12-25")
        })
        .times(1)
        .returning(|_, _, _| Ok(()));

    let scheduled = service(
        accounts,
        dispatch(MockNotificationRepository::new(), mailer),
    )
    .execute(&principal(AccountStatus::Ativa), " ANA@exemplo.com ")
    .await
    .unwrap();

    assert_eq!(scheduled, due);
}

#[tokio::test]
async fn br_37_a_deactivated_account_cannot_schedule_deletion_without_reactivating() {
    let mut accounts = MockAccountRepository::new();
    accounts.expect_set_status().never();

    let result = service(accounts, silent_dispatch())
        .execute(&principal(AccountStatus::Desativada), "ana@exemplo.com")
        .await;

    assert!(matches!(result, Err(AccountAppError::Access(_))));
}

/// Questões em contestação são do módulo de questões, que ainda não existe. A regra é que
/// elas não barram a exclusão: o caso de uso só conhece conta, usuário, avisos e relógio,
/// e os mocks estritos falham se ele consultar qualquer outra coisa antes de agendar.
#[tokio::test]
async fn ac_61_br_39_deletion_is_not_blocked_by_open_disputes() {
    let mut accounts = MockAccountRepository::new();
    accounts
        .expect_set_status()
        .withf(|_, status, due, _| *status == AccountStatus::ExclusaoAgendada && due.is_some())
        .times(1)
        .returning(|_, _, _, _| Ok(()));

    let result = service(accounts, silent_dispatch())
        .execute(&principal(AccountStatus::Ativa), "ana@exemplo.com")
        .await;

    assert_eq!(result.unwrap(), NOW + Duration::days(30));
}
