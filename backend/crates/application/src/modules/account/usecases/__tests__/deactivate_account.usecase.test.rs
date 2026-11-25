use super::*;
use crate::modules::account::{AccountAppError, MockAccountRepository};
use crate::modules::auth::{MockUserRepository, Principal, User};
use crate::modules::notifications::{
    DispatchNotification, MockAccountMailer, MockNotificationRepository,
};
use crate::shared::MockClock;
use domain::modules::auth::{AccountStatus, Email, SessionId, UserId};
use domain::modules::notifications::NotificationKind;
use std::sync::Arc;
use time::OffsetDateTime;
use time::macros::datetime;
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

fn email_only(kind: NotificationKind) -> Arc<DispatchNotification> {
    let mut mailer = MockAccountMailer::new();
    mailer
        .expect_send()
        .withf(move |to, sent, _| to.as_str() == "ana@exemplo.com" && *sent == kind)
        .times(1)
        .returning(|_, _, _| Ok(()));
    dispatch(MockNotificationRepository::new(), mailer)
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
) -> DeactivateAccount {
    DeactivateAccount::new(Arc::new(accounts), users(), dispatch, clock())
}

#[tokio::test]
async fn ac_53_br_35_deactivate_sets_status_revokes_sessions_and_notifies() {
    let mut accounts = MockAccountRepository::new();
    accounts
        .expect_set_status()
        .withf(|user, status, due, revoke_at| {
            *user == UserId(Uuid::from_u128(1))
                && *status == AccountStatus::Desativada
                && due.is_none()
                && *revoke_at == Some(NOW)
        })
        .times(1)
        .returning(|_, _, _, _| Ok(()));

    let result = service(accounts, email_only(NotificationKind::AccountDeactivated))
        .execute(&principal(AccountStatus::Ativa))
        .await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn br_35_an_account_that_is_not_active_cannot_be_deactivated() {
    let mut accounts = MockAccountRepository::new();
    accounts.expect_set_status().never();

    let result = service(accounts, silent_dispatch())
        .execute(&principal(AccountStatus::Desativada))
        .await;

    assert!(matches!(result, Err(AccountAppError::Access(_))));
}
