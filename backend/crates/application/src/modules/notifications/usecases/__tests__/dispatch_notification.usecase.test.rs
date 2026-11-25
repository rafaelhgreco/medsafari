use super::*;
use crate::modules::notifications::{
    MockAccountMailer, MockNotificationRepository, NotificationPayload,
};
use crate::shared::MockClock;
use domain::modules::auth::{AccountStatus, Email, UserId};
use domain::modules::notifications::NotificationKind;
use std::sync::Arc;
use time::macros::datetime;
use uuid::Uuid;

const NOW: time::OffsetDateTime = datetime!(2026-11-25 10:00 UTC);

fn target(account: AccountStatus) -> NotificationTarget {
    NotificationTarget {
        user_id: UserId(Uuid::from_u128(1)),
        email: Email::parse("ana@exemplo.com").unwrap(),
        account,
    }
}

fn service(
    notifications: MockNotificationRepository,
    mailer: MockAccountMailer,
) -> DispatchNotification {
    let mut clock = MockClock::new();
    clock.expect_now().returning(|| NOW);
    DispatchNotification::new(Arc::new(notifications), Arc::new(mailer), Arc::new(clock))
}

#[tokio::test]
async fn ac_67_br_42_dispatches_email_and_site() {
    let mut notifications = MockNotificationRepository::new();
    notifications
        .expect_insert()
        .withf(|n| n.kind == NotificationKind::VerificationDecided && n.created_at == NOW)
        .times(1)
        .returning(|_| Ok(()));
    let mut mailer = MockAccountMailer::new();
    mailer
        .expect_send()
        .withf(|to, kind, _| {
            to.as_str() == "ana@exemplo.com" && *kind == NotificationKind::VerificationDecided
        })
        .times(1)
        .returning(|_, _, _| Ok(()));

    let result = service(notifications, mailer)
        .execute(
            target(AccountStatus::Ativa),
            NotificationKind::VerificationDecided,
            NotificationPayload::default(),
        )
        .await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn ac_68_br_42_site_only_sends_no_email() {
    let mut notifications = MockNotificationRepository::new();
    notifications.expect_insert().times(1).returning(|_| Ok(()));
    let mut mailer = MockAccountMailer::new();
    mailer.expect_send().never();

    let result = service(notifications, mailer)
        .execute(
            target(AccountStatus::Ativa),
            NotificationKind::ProofReceived,
            NotificationPayload::default(),
        )
        .await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn ac_54_br_35_deactivated_account_gets_only_account_related_email() {
    let mut notifications = MockNotificationRepository::new();
    notifications.expect_insert().returning(|_| Ok(()));
    let mut mailer = MockAccountMailer::new();
    mailer
        .expect_send()
        .withf(|_, kind, _| *kind == NotificationKind::AccountDeactivated)
        .times(1)
        .returning(|_, _, _| Ok(()));
    let service = service(notifications, mailer);

    service
        .execute(
            target(AccountStatus::Desativada),
            NotificationKind::VerificationDecided,
            NotificationPayload::default(),
        )
        .await
        .unwrap();
    service
        .execute(
            target(AccountStatus::Desativada),
            NotificationKind::AccountDeactivated,
            NotificationPayload::default(),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn ac_57_br_37_scheduled_deletion_account_still_gets_deletion_emails() {
    let mut notifications = MockNotificationRepository::new();
    notifications.expect_insert().never();
    let mut mailer = MockAccountMailer::new();
    mailer.expect_send().times(1).returning(|_, _, _| Ok(()));

    let result = service(notifications, mailer)
        .execute(
            target(AccountStatus::ExclusaoAgendada),
            NotificationKind::DeletionScheduled,
            NotificationPayload::default(),
        )
        .await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn br_42_payload_travels_with_the_email_and_the_site_notice() {
    let payload = NotificationPayload::default().with("reason", "ilegivel");
    let mut notifications = MockNotificationRepository::new();
    notifications
        .expect_insert()
        .withf(|n| n.payload.get("reason") == Some("ilegivel"))
        .returning(|_| Ok(()));
    let mut mailer = MockAccountMailer::new();
    mailer
        .expect_send()
        .withf(|_, _, payload| payload.get("reason") == Some("ilegivel"))
        .returning(|_, _, _| Ok(()));

    let result = service(notifications, mailer)
        .execute(
            target(AccountStatus::Ativa),
            NotificationKind::VerificationDecided,
            payload,
        )
        .await;

    assert!(result.is_ok());
}
