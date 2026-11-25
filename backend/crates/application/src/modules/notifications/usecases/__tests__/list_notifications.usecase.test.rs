use super::*;
use crate::modules::auth::Principal;
use crate::modules::notifications::{
    MockNotificationRepository, NotificationAppError, NotificationPayload, StoredNotification,
};
use domain::modules::auth::{AccountStatus, SessionId, UserId};
use domain::modules::notifications::NotificationKind;
use std::sync::Arc;
use time::macros::datetime;
use uuid::Uuid;

fn principal(status: AccountStatus) -> Principal {
    Principal {
        user_id: UserId(Uuid::from_u128(1)),
        session_id: SessionId(Uuid::from_u128(2)),
        terms_pending: false,
        account_status: status,
        is_staff: false,
    }
}

#[tokio::test]
async fn ac_69_br_42_list_returns_own_notifications_only() {
    let mut notifications = MockNotificationRepository::new();
    notifications
        .expect_list()
        .withf(|user, limit| *user == UserId(Uuid::from_u128(1)) && *limit == 100)
        .returning(|_, _| {
            Ok(vec![StoredNotification {
                id: Uuid::nil(),
                kind: NotificationKind::ProofReceived,
                payload: NotificationPayload::default(),
                created_at: datetime!(2026-11-25 10:00 UTC),
                read_at: None,
            }])
        });

    let found = ListNotifications::new(Arc::new(notifications))
        .execute(&principal(AccountStatus::Ativa), 9999)
        .await
        .unwrap();

    assert_eq!(found.len(), 1);
}

#[tokio::test]
async fn br_35_list_rejects_deactivated_account() {
    let result = ListNotifications::new(Arc::new(MockNotificationRepository::new()))
        .execute(&principal(AccountStatus::Desativada), 10)
        .await;

    assert!(matches!(result, Err(NotificationAppError::Access(_))));
}
