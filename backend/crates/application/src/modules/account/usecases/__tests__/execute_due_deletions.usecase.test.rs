use super::*;
use crate::modules::account::{DueAccount, MockAccountRepository};
use crate::modules::notifications::{
    DispatchNotification, MockAccountMailer, MockNotificationRepository,
};
use crate::modules::verification::MockFileStorage;
use crate::shared::MockClock;
use domain::modules::auth::{Email, UserId};
use domain::modules::notifications::NotificationKind;
use std::sync::Arc;
use time::OffsetDateTime;
use time::macros::datetime;
use uuid::Uuid;

const NOW: OffsetDateTime = datetime!(2026-11-25 10:00 UTC);

fn clock() -> Arc<MockClock> {
    let mut clock = MockClock::new();
    clock.expect_now().returning(|| NOW);
    Arc::new(clock)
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

use mockall::Sequence;

fn due() -> DueAccount {
    DueAccount {
        user_id: UserId(Uuid::from_u128(1)),
        email: Email::parse("ana@exemplo.com").unwrap(),
    }
}

fn service(
    accounts: MockAccountRepository,
    storage: MockFileStorage,
    dispatch: Arc<DispatchNotification>,
) -> ExecuteDueDeletions {
    ExecuteDueDeletions::new(Arc::new(accounts), Arc::new(storage), dispatch, clock())
}

#[tokio::test]
async fn ac_59_br_38_execute_deletes_files_then_erases_and_sends_final_email() {
    let mut sequence = Sequence::new();
    let mut accounts = MockAccountRepository::new();
    accounts
        .expect_due_for_deletion()
        .withf(|now, _| *now == NOW)
        .returning(|_, _| Ok(vec![due()]));
    accounts
        .expect_stored_file_keys()
        .returning(|_| Ok(vec!["evidence-a".into(), "export-b".into()]));
    let mut storage = MockFileStorage::new();
    storage
        .expect_delete()
        .times(2)
        .in_sequence(&mut sequence)
        .returning(|_| Ok(()));
    accounts
        .expect_erase()
        .withf(|user| *user == UserId(Uuid::from_u128(1)))
        .times(1)
        .in_sequence(&mut sequence)
        .returning(|_| Ok(()));

    let erased = service(
        accounts,
        storage,
        email_only(NotificationKind::DeletionCompleted),
    )
    .execute()
    .await
    .unwrap();

    assert_eq!(erased, 1);
}

#[tokio::test]
async fn ac_59_br_38_execute_is_idempotent_when_the_file_is_already_gone() {
    let mut accounts = MockAccountRepository::new();
    accounts
        .expect_due_for_deletion()
        .returning(|_, _| Ok(vec![due()]));
    accounts
        .expect_stored_file_keys()
        .returning(|_| Ok(vec!["evidence-a".into()]));
    accounts.expect_erase().times(1).returning(|_| Ok(()));
    let mut storage = MockFileStorage::new();
    storage.expect_delete().returning(|_| Ok(()));

    let erased = service(accounts, storage, silent_dispatch())
        .execute()
        .await
        .unwrap();

    assert_eq!(erased, 1);
}

#[tokio::test]
async fn br_38_execute_with_nothing_due_does_nothing() {
    let mut accounts = MockAccountRepository::new();
    accounts
        .expect_due_for_deletion()
        .returning(|_, _| Ok(vec![]));
    accounts.expect_erase().never();

    let erased = service(accounts, MockFileStorage::new(), silent_dispatch())
        .execute()
        .await
        .unwrap();

    assert_eq!(erased, 0);
}
