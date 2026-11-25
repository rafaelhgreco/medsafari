use super::*;
use crate::modules::auth::Principal;
use crate::modules::notifications::{MockNotificationRepository, NotificationAppError};
use crate::shared::MockClock;
use domain::modules::auth::{AccountStatus, SessionId, UserId};
use std::sync::Arc;
use time::macros::datetime;
use uuid::Uuid;

fn principal() -> Principal {
    Principal {
        user_id: UserId(Uuid::from_u128(1)),
        session_id: SessionId(Uuid::from_u128(2)),
        terms_pending: false,
        account_status: AccountStatus::Ativa,
        is_staff: false,
    }
}

fn service(notifications: MockNotificationRepository) -> MarkNotificationRead {
    let mut clock = MockClock::new();
    clock
        .expect_now()
        .returning(|| datetime!(2026-11-25 10:00 UTC));
    MarkNotificationRead::new(Arc::new(notifications), Arc::new(clock))
}

#[tokio::test]
async fn ac_69_br_42_mark_read_records_the_time_for_the_owner() {
    let mut notifications = MockNotificationRepository::new();
    notifications
        .expect_mark_read()
        .withf(|user, id, at| {
            *user == UserId(Uuid::from_u128(1))
                && *id == Uuid::from_u128(9)
                && *at == datetime!(2026-11-25 10:00 UTC)
        })
        .returning(|_, _, _| Ok(true));

    let result = service(notifications)
        .execute(&principal(), Uuid::from_u128(9))
        .await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn ac_69_br_42_marking_someone_elses_notification_is_not_found() {
    let mut notifications = MockNotificationRepository::new();
    notifications
        .expect_mark_read()
        .returning(|_, _, _| Ok(false));

    let result = service(notifications)
        .execute(&principal(), Uuid::from_u128(9))
        .await;

    assert!(matches!(result, Err(NotificationAppError::NotFound)));
}
