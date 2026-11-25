mod support;

use adapters_postgres::PgStore;
use application::modules::notifications::{
    NewNotification, NotificationPayload, NotificationRepository,
};
use domain::modules::auth::UserId;
use domain::modules::notifications::NotificationKind;
use support::{TestDb, test_db};
use time::macros::datetime;
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

const NOW: OffsetDateTime = datetime!(2026-11-25 10:00 UTC);

async fn user(db: &TestDb, email: &str) -> UserId {
    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO users (id, email, email_verified_at, created_at) VALUES ($1, $2, now(), now())",
    )
    .bind(id)
    .bind(email)
    .execute(&db.pool)
    .await
    .unwrap();
    UserId(id)
}

fn notice(owner: UserId, kind: NotificationKind, at: OffsetDateTime) -> NewNotification {
    NewNotification {
        user_id: owner,
        kind,
        payload: NotificationPayload::default(),
        created_at: at,
    }
}

#[tokio::test]
async fn ac_67_br_42_notifications_list_newest_first_and_only_the_owners() {
    let db = test_db().await;
    let store = PgStore::new(db.pool.clone());
    let owner = user(&db, "ana@exemplo.com").await;
    let other = user(&db, "bia@exemplo.com").await;
    store
        .insert(notice(
            owner,
            NotificationKind::ProofReceived,
            NOW - Duration::hours(2),
        ))
        .await
        .unwrap();
    store
        .insert(notice(owner, NotificationKind::VerificationDecided, NOW))
        .await
        .unwrap();
    store
        .insert(notice(other, NotificationKind::BadgeRevoked, NOW))
        .await
        .unwrap();

    let listed = store.list(owner, 10).await.unwrap();

    let kinds: Vec<_> = listed.iter().map(|n| n.kind).collect();
    assert_eq!(
        kinds,
        [
            NotificationKind::VerificationDecided,
            NotificationKind::ProofReceived
        ]
    );
    assert_eq!(store.list(owner, 1).await.unwrap().len(), 1);
}

#[tokio::test]
async fn ac_67_br_42_payload_round_trips() {
    let db = test_db().await;
    let store = PgStore::new(db.pool.clone());
    let owner = user(&db, "ana@exemplo.com").await;
    let mut data = notice(owner, NotificationKind::VerificationDecided, NOW);
    data.payload = NotificationPayload::default()
        .with("reason", "ilegível \"quase\"")
        .with("item", "crm");

    store.insert(data).await.unwrap();

    let listed = store.list(owner, 10).await.unwrap();
    assert_eq!(listed[0].payload.get("reason"), Some("ilegível \"quase\""));
    assert_eq!(listed[0].payload.get("item"), Some("crm"));
    assert_eq!(listed[0].read_at, None);
}

#[tokio::test]
async fn ac_69_br_42_mark_read_only_for_the_owner_and_keeps_the_first_time() {
    let db = test_db().await;
    let store = PgStore::new(db.pool.clone());
    let owner = user(&db, "ana@exemplo.com").await;
    let other = user(&db, "bia@exemplo.com").await;
    store
        .insert(notice(owner, NotificationKind::ProofReceived, NOW))
        .await
        .unwrap();
    let id = store.list(owner, 1).await.unwrap()[0].id;

    assert!(!store.mark_read(other, id, NOW).await.unwrap());
    assert!(store.mark_read(owner, id, NOW).await.unwrap());
    assert!(
        store
            .mark_read(owner, id, NOW + Duration::hours(1))
            .await
            .unwrap()
    );

    assert_eq!(store.list(owner, 1).await.unwrap()[0].read_at, Some(NOW));
}
