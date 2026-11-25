use super::*;
use crate::AuthSettings;
use crate::modules::account::{AccountAppError, MockDataExportRepository};
use crate::modules::auth::{MockIdGenerator, MockUserRepository, Principal, User};
use crate::modules::notifications::{
    DispatchNotification, MockAccountMailer, MockNotificationRepository,
};
use crate::modules::verification::MockFileStorage;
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

fn ids() -> Arc<MockIdGenerator> {
    let mut ids = MockIdGenerator::new();
    ids.expect_uuid().returning(|| Uuid::from_u128(42));
    Arc::new(ids)
}

fn service(
    exports: MockDataExportRepository,
    storage: MockFileStorage,
    dispatch: Arc<DispatchNotification>,
) -> RequestDataExport {
    RequestDataExport::new(
        Arc::new(exports),
        Arc::new(storage),
        users(),
        dispatch,
        ids(),
        clock(),
        AuthSettings::default(),
    )
}

#[tokio::test]
async fn ac_63_br_41_export_stores_json_and_notifies() {
    let mut exports = MockDataExportRepository::new();
    exports.expect_last_requested_at().returning(|_| Ok(None));
    exports
        .expect_build_document()
        .withf(|user, at| *user == UserId(Uuid::from_u128(1)) && *at == NOW)
        .returning(|_, _| Ok(b"{\"conta\":{}}".to_vec()));
    exports
        .expect_insert()
        .withf(|export| {
            export.id == Uuid::from_u128(42)
                && export.file_key == "export-00000000-0000-0000-0000-00000000002a"
                && export.expires_at == NOW + Duration::days(7)
        })
        .times(1)
        .returning(|_| Ok(()));
    let mut storage = MockFileStorage::new();
    storage
        .expect_put()
        .withf(|key, bytes, content_type| {
            key.starts_with("export-")
                && bytes == b"{\"conta\":{}}"
                && content_type == "application/json"
        })
        .times(1)
        .returning(|_, _, _| Ok(()));

    let id = service(exports, storage, email_only(NotificationKind::ExportReady))
        .execute(&principal(AccountStatus::Ativa))
        .await
        .unwrap();

    assert_eq!(id, Uuid::from_u128(42));
}

#[tokio::test]
async fn ac_65_br_41_second_export_within_24h_is_refused() {
    let mut exports = MockDataExportRepository::new();
    exports
        .expect_last_requested_at()
        .returning(|_| Ok(Some(NOW - Duration::hours(2))));
    exports.expect_build_document().never();

    let result = service(exports, MockFileStorage::new(), silent_dispatch())
        .execute(&principal(AccountStatus::Ativa))
        .await;

    assert!(matches!(result, Err(AccountAppError::TooSoon)));
}

#[tokio::test]
async fn ac_65_br_41_an_export_older_than_24h_allows_a_new_one() {
    let mut exports = MockDataExportRepository::new();
    exports
        .expect_last_requested_at()
        .returning(|_| Ok(Some(NOW - Duration::hours(25))));
    exports
        .expect_build_document()
        .returning(|_, _| Ok(b"{}".to_vec()));
    exports.expect_insert().returning(|_| Ok(()));
    let mut storage = MockFileStorage::new();
    storage.expect_put().returning(|_, _, _| Ok(()));

    let result = service(exports, storage, silent_dispatch())
        .execute(&principal(AccountStatus::Ativa))
        .await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn br_35_export_rejects_deactivated_account() {
    let result = service(
        MockDataExportRepository::new(),
        MockFileStorage::new(),
        silent_dispatch(),
    )
    .execute(&principal(AccountStatus::Desativada))
    .await;

    assert!(matches!(result, Err(AccountAppError::Access(_))));
}
