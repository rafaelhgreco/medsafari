use super::*;
use crate::modules::account::{AccountAppError, MockDataExportRepository, StoredExport};
use crate::modules::auth::Principal;
use crate::modules::verification::MockFileStorage;
use crate::shared::MockClock;
use domain::modules::auth::{AccountStatus, SessionId, UserId};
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

fn stored(owner: u128, expires_at: OffsetDateTime) -> StoredExport {
    StoredExport {
        id: Uuid::from_u128(9),
        user_id: UserId(Uuid::from_u128(owner)),
        file_key: "export-9".into(),
        expires_at,
    }
}

fn service(found: Option<StoredExport>, storage: MockFileStorage) -> DownloadDataExport {
    let mut exports = MockDataExportRepository::new();
    exports.expect_find().returning(move |_| Ok(found.clone()));
    DownloadDataExport::new(Arc::new(exports), Arc::new(storage), clock())
}

#[tokio::test]
async fn ac_64_br_41_download_returns_the_file_to_its_owner() {
    let mut storage = MockFileStorage::new();
    storage
        .expect_get()
        .withf(|key| key == "export-9")
        .returning(|_| Ok(Some(b"{}".to_vec())));

    let bytes = service(Some(stored(1, NOW + Duration::days(3))), storage)
        .execute(&principal(AccountStatus::Ativa), Uuid::from_u128(9))
        .await
        .unwrap();

    assert_eq!(bytes, b"{}");
}

#[tokio::test]
async fn ac_64_br_41_download_refuses_other_account() {
    let mut storage = MockFileStorage::new();
    storage.expect_get().never();

    let result = service(Some(stored(999, NOW + Duration::days(3))), storage)
        .execute(&principal(AccountStatus::Ativa), Uuid::from_u128(9))
        .await;

    assert!(matches!(result, Err(AccountAppError::NotFound)));
}

#[tokio::test]
async fn ac_66_br_41_download_refuses_expired_link() {
    let mut storage = MockFileStorage::new();
    storage.expect_get().never();

    let result = service(Some(stored(1, NOW - Duration::days(1))), storage)
        .execute(&principal(AccountStatus::Ativa), Uuid::from_u128(9))
        .await;

    assert!(matches!(result, Err(AccountAppError::NotFound)));
}

#[tokio::test]
async fn ac_66_br_41_download_of_unknown_export_is_not_found() {
    let result = service(None, MockFileStorage::new())
        .execute(&principal(AccountStatus::Ativa), Uuid::from_u128(9))
        .await;

    assert!(matches!(result, Err(AccountAppError::NotFound)));
}
