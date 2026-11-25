use super::*;
use crate::modules::auth::MockIdGenerator;
use crate::modules::badges::{BadgeSpec, MockBadgeRepository};
use domain::modules::auth::UserId;
use domain::modules::badges::BadgeType;
use std::sync::{Arc, Mutex};
use time::macros::datetime;
use uuid::Uuid;

fn grant(badges: Vec<BadgeSpec>) -> BadgeGrant {
    BadgeGrant {
        user_id: UserId(Uuid::from_u128(1)),
        verification_id: Uuid::from_u128(7),
        badges,
    }
}

fn service(badges: MockBadgeRepository) -> GrantBadgesForVerification {
    let counter = Mutex::new(100u128);
    let mut ids = MockIdGenerator::new();
    ids.expect_uuid().returning(move || {
        let mut next = counter.lock().unwrap();
        *next += 1;
        Uuid::from_u128(*next)
    });
    GrantBadgesForVerification::new(Arc::new(badges), Arc::new(ids))
}

#[tokio::test]
async fn ac_17_br_19_grant_stores_every_requested_badge_with_detail() {
    let stored = Arc::new(Mutex::new(Vec::new()));
    let sink = stored.clone();
    let mut badges = MockBadgeRepository::new();
    badges.expect_insert().times(2).returning(move |badge| {
        sink.lock().unwrap().push(badge);
        Ok(())
    });

    service(badges)
        .execute(&grant(vec![
            BadgeSpec {
                kind: BadgeType::Medico,
                detail: None,
                valid_until: None,
            },
            BadgeSpec {
                kind: BadgeType::Especialista,
                detail: Some("Cardiologia".into()),
                valid_until: None,
            },
        ]))
        .await
        .unwrap();

    let stored = stored.lock().unwrap();
    assert_eq!(stored[0].kind, BadgeType::Medico);
    assert_eq!(stored[1].detail.as_deref(), Some("Cardiologia"));
    assert_eq!(stored[1].verification_id, Uuid::from_u128(7));
    assert_ne!(stored[0].id, stored[1].id);
}

#[tokio::test]
async fn ac_41_br_13_grant_keeps_valid_until() {
    let until = datetime!(2027-12-31 23:59:59 UTC);
    let mut badges = MockBadgeRepository::new();
    badges
        .expect_insert()
        .withf(move |badge| badge.valid_until == Some(until))
        .times(1)
        .returning(|_| Ok(()));

    let result = service(badges)
        .execute(&grant(vec![BadgeSpec {
            kind: BadgeType::Estudante,
            detail: None,
            valid_until: Some(until),
        }]))
        .await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn ac_39_br_08_grant_with_no_badges_stores_nothing() {
    let mut badges = MockBadgeRepository::new();
    badges.expect_insert().never();

    let result = service(badges).execute(&grant(vec![])).await;

    assert!(result.is_ok());
}
