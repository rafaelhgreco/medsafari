use crate::modules::auth::{MockUserRepository, Principal, User};
use crate::modules::badges::MockBadgeRepository;
use crate::modules::notifications::{
    DispatchNotification, MockAccountMailer, MockNotificationRepository,
};
use crate::modules::verification::{DecisionError, DecisionNotifier, MockSuspensionRepository};
use crate::shared::MockClock;
use domain::modules::auth::{AccountStatus, Email, SessionId, UserId};
use domain::modules::notifications::NotificationKind;
use std::sync::Arc;
use time::OffsetDateTime;
use time::macros::datetime;
use uuid::Uuid;

const NOW: OffsetDateTime = datetime!(2026-11-25 10:00 UTC);
const OWNER: u128 = 1;
const STAFF: u128 = 100;

fn principal(is_staff: bool) -> Principal {
    Principal {
        user_id: UserId(Uuid::from_u128(if is_staff { STAFF } else { OWNER })),
        session_id: SessionId(Uuid::from_u128(2)),
        terms_pending: false,
        account_status: AccountStatus::Ativa,
        is_staff,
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
            id: UserId(Uuid::from_u128(OWNER)),
            email: Email::parse("ana@exemplo.com").unwrap(),
            display_name: None,
        }))
    });
    users
        .expect_find_account_status()
        .returning(|_| Ok(Some(AccountStatus::Ativa)));
    Arc::new(users)
}

fn notifier(
    notifications: MockNotificationRepository,
    mailer: MockAccountMailer,
) -> Arc<DecisionNotifier> {
    let dispatch = DispatchNotification::new(Arc::new(notifications), Arc::new(mailer), clock());
    Arc::new(DecisionNotifier::new(users(), Arc::new(dispatch)))
}

fn silent_notifier() -> Arc<DecisionNotifier> {
    let mut notifications = MockNotificationRepository::new();
    notifications.expect_insert().returning(|_| Ok(()));
    let mut mailer = MockAccountMailer::new();
    mailer.expect_send().returning(|_, _, _| Ok(()));
    notifier(notifications, mailer)
}

use crate::modules::verification::ConfirmFraud;

fn service(
    badges: MockBadgeRepository,
    suspension: MockSuspensionRepository,
    notifier: Arc<DecisionNotifier>,
) -> ConfirmFraud {
    ConfirmFraud::new(Arc::new(badges), Arc::new(suspension), notifier, clock())
}

#[tokio::test]
async fn ac_44_br_28_fraud_revokes_everything_and_suspends() {
    let mut badges = MockBadgeRepository::new();
    badges
        .expect_revoke_all()
        .withf(|user, at| *user == UserId(Uuid::from_u128(OWNER)) && *at == NOW)
        .times(1)
        .returning(|_, _| Ok(3));
    let mut suspension = MockSuspensionRepository::new();
    suspension
        .expect_suspend_and_revoke_sessions()
        .withf(|user, at| *user == UserId(Uuid::from_u128(OWNER)) && *at == NOW)
        .times(1)
        .returning(|_, _| Ok(()));
    let mut notifications = MockNotificationRepository::new();
    notifications
        .expect_insert()
        .withf(|n| {
            n.kind == NotificationKind::BadgeRevoked
                && n.payload.get("reason") == Some("fraude confirmada")
        })
        .times(1)
        .returning(|_| Ok(()));

    let result = service(
        badges,
        suspension,
        notifier(notifications, MockAccountMailer::new()),
    )
    .execute(
        &principal(true),
        UserId(Uuid::from_u128(OWNER)),
        "fraude confirmada",
    )
    .await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn ac_44_br_28_fraud_needs_a_note() {
    let mut badges = MockBadgeRepository::new();
    badges.expect_revoke_all().never();
    let mut suspension = MockSuspensionRepository::new();
    suspension.expect_suspend_and_revoke_sessions().never();

    let result = service(badges, suspension, silent_notifier())
        .execute(&principal(true), UserId(Uuid::from_u128(OWNER)), " ")
        .await;

    assert!(matches!(result, Err(DecisionError::Invalid(_))));
}

#[tokio::test]
async fn ac_35_br_24_fraud_rejects_non_staff() {
    let result = service(
        MockBadgeRepository::new(),
        MockSuspensionRepository::new(),
        silent_notifier(),
    )
    .execute(&principal(false), UserId(Uuid::from_u128(OWNER)), "nota")
    .await;

    assert!(matches!(result, Err(DecisionError::Access(_))));
}
