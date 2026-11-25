use super::*;
use crate::modules::auth::Principal;
use crate::modules::badges::{BadgesAppError, MockBadgeRepository};
use crate::shared::MockClock;
use domain::modules::auth::{AccountStatus, SessionId, UserId};
use domain::modules::badges::{Badge, BadgeType};
use std::sync::Arc;
use time::macros::datetime;
use uuid::Uuid;

const NOW: time::OffsetDateTime = datetime!(2026-11-25 10:00 UTC);

fn principal(status: AccountStatus) -> Principal {
    Principal {
        user_id: UserId(Uuid::from_u128(1)),
        session_id: SessionId(Uuid::from_u128(2)),
        terms_pending: false,
        account_status: status,
        is_staff: false,
    }
}

fn badge(kind: BadgeType) -> Badge {
    Badge {
        id: Uuid::nil(),
        kind,
        detail: None,
        verification_id: Uuid::nil(),
        valid_until: None,
        revoked_at: None,
    }
}

fn service(badges: MockBadgeRepository) -> ListBadges {
    let mut clock = MockClock::new();
    clock.expect_now().returning(|| NOW);
    ListBadges::new(Arc::new(badges), Arc::new(clock))
}

#[tokio::test]
async fn ac_39_br_08_list_without_verified_items_is_empty() {
    let mut badges = MockBadgeRepository::new();
    badges.expect_list_active().returning(|_, _| Ok(vec![]));

    let view = service(badges)
        .execute(&principal(AccountStatus::Ativa))
        .await
        .unwrap();

    assert!(view.active.is_empty());
    assert_eq!(view.primary, None);
}

#[tokio::test]
async fn ac_40_br_10_list_reports_primary_badge() {
    let mut badges = MockBadgeRepository::new();
    badges
        .expect_list_active()
        .withf(|user, now| *user == UserId(Uuid::from_u128(1)) && *now == NOW)
        .returning(|_, _| {
            Ok(vec![
                badge(BadgeType::Especialista),
                badge(BadgeType::Mestre),
            ])
        });

    let view = service(badges)
        .execute(&principal(AccountStatus::Ativa))
        .await
        .unwrap();

    assert_eq!(view.active.len(), 2);
    assert_eq!(view.primary, Some(BadgeType::Mestre));
}

#[tokio::test]
async fn br_35_list_rejects_deactivated_account() {
    let result = service(MockBadgeRepository::new())
        .execute(&principal(AccountStatus::Desativada))
        .await;

    assert!(matches!(result, Err(BadgesAppError::Access(_))));
}
