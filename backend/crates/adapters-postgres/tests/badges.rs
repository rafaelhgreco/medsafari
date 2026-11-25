mod support;

use adapters_postgres::PgStore;
use application::modules::badges::{BadgeRepository, NewBadge};
use application::modules::verification::VerificationRepository;
use domain::modules::auth::{AccountStatus, UserId};
use domain::modules::badges::BadgeType;
use domain::modules::verification::{Verification, VerificationItemType, VerificationMethod};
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

async fn store() -> (PgStore, TestDb) {
    let db = test_db().await;
    (PgStore::new(db.pool.clone()), db)
}

async fn verification(store: &PgStore, owner: UserId) -> Uuid {
    let verification = Verification::submit(
        Uuid::new_v4(),
        owner.0,
        VerificationItemType::Pos,
        Uuid::new_v4(),
        VerificationMethod::Comprovante,
        NOW,
        false,
    );
    VerificationRepository::insert(store, &verification, None)
        .await
        .unwrap();
    verification.id
}

fn badge(
    owner: UserId,
    verification_id: Uuid,
    kind: BadgeType,
    valid_until: Option<OffsetDateTime>,
) -> NewBadge {
    NewBadge {
        id: Uuid::new_v4(),
        user_id: owner,
        kind,
        detail: None,
        verification_id,
        valid_until,
    }
}

#[tokio::test]
async fn ac_39_br_08_list_active_skips_revoked_and_expired_badges() {
    let (store, db) = store().await;
    let owner = user(&db, "ana@exemplo.com").await;
    let v = verification(&store, owner).await;
    let mut specialist = badge(owner, v, BadgeType::Especialista, None);
    specialist.detail = Some("Cardiologia".into());
    BadgeRepository::insert(&store, specialist).await.unwrap();
    BadgeRepository::insert(
        &store,
        badge(
            owner,
            v,
            BadgeType::Estudante,
            Some(NOW - Duration::days(1)),
        ),
    )
    .await
    .unwrap();
    BadgeRepository::insert(
        &store,
        badge(owner, v, BadgeType::Medico, Some(NOW + Duration::days(1))),
    )
    .await
    .unwrap();
    let revoked = badge(owner, v, BadgeType::Mestre, None);
    let revoked_id = revoked.id;
    BadgeRepository::insert(&store, revoked).await.unwrap();
    sqlx::query("UPDATE badges SET revoked_at = $2 WHERE id = $1")
        .bind(revoked_id)
        .bind(NOW)
        .execute(&db.pool)
        .await
        .unwrap();

    let active = store.list_active(owner, NOW).await.unwrap();

    let mut kinds: Vec<_> = active.iter().map(|b| b.kind.as_str()).collect();
    kinds.sort();
    assert_eq!(kinds, ["especialista", "medico"]);
    let specialist = active
        .iter()
        .find(|b| b.kind == BadgeType::Especialista)
        .unwrap();
    assert_eq!(specialist.detail.as_deref(), Some("Cardiologia"));
    assert_eq!(specialist.verification_id, v);
}

#[tokio::test]
async fn ac_43_br_27_revoke_for_verification_revokes_derived_badges_only() {
    let (store, db) = store().await;
    let owner = user(&db, "ana@exemplo.com").await;
    let first = verification(&store, owner).await;
    let second = verification(&store, owner).await;
    BadgeRepository::insert(&store, badge(owner, first, BadgeType::Medico, None))
        .await
        .unwrap();
    BadgeRepository::insert(&store, badge(owner, first, BadgeType::Especialista, None))
        .await
        .unwrap();
    BadgeRepository::insert(&store, badge(owner, second, BadgeType::Mestre, None))
        .await
        .unwrap();

    let revoked = store.revoke_for_verification(first, NOW).await.unwrap();

    assert_eq!(revoked, 2);
    let left = store.list_active(owner, NOW).await.unwrap();
    assert_eq!(left.len(), 1);
    assert_eq!(left[0].kind, BadgeType::Mestre);
    assert_eq!(store.revoke_for_verification(first, NOW).await.unwrap(), 0);
}

#[tokio::test]
async fn ac_44_br_28_revoke_all_revokes_every_badge_of_the_user() {
    let (store, db) = store().await;
    let owner = user(&db, "ana@exemplo.com").await;
    let other = user(&db, "bia@exemplo.com").await;
    let v = verification(&store, owner).await;
    let w = verification(&store, other).await;
    BadgeRepository::insert(&store, badge(owner, v, BadgeType::Medico, None))
        .await
        .unwrap();
    BadgeRepository::insert(&store, badge(owner, v, BadgeType::Mestre, None))
        .await
        .unwrap();
    BadgeRepository::insert(&store, badge(other, w, BadgeType::Medico, None))
        .await
        .unwrap();

    let revoked = store.revoke_all(owner, NOW).await.unwrap();

    assert_eq!(revoked, 2);
    assert!(store.list_active(owner, NOW).await.unwrap().is_empty());
    assert_eq!(store.list_active(other, NOW).await.unwrap().len(), 1);
}

#[tokio::test]
async fn ac_41_br_13_revoke_expired_counts_only_past_valid_until() {
    let (store, db) = store().await;
    let owner = user(&db, "ana@exemplo.com").await;
    let v = verification(&store, owner).await;
    BadgeRepository::insert(
        &store,
        badge(
            owner,
            v,
            BadgeType::Estudante,
            Some(NOW - Duration::days(1)),
        ),
    )
    .await
    .unwrap();
    BadgeRepository::insert(
        &store,
        badge(owner, v, BadgeType::Medico, Some(NOW + Duration::days(1))),
    )
    .await
    .unwrap();
    BadgeRepository::insert(&store, badge(owner, v, BadgeType::Mestre, None))
        .await
        .unwrap();

    let revoked = store.revoke_expired(NOW).await.unwrap();

    assert_eq!(revoked, 1);
    assert_eq!(store.revoke_expired(NOW).await.unwrap(), 0);
}

#[tokio::test]
async fn ac_41_br_13_expiring_students_query_respects_window_type_and_warning() {
    let (store, db) = store().await;
    let owner = user(&db, "ana@exemplo.com").await;
    let v = verification(&store, owner).await;
    let soon = badge(
        owner,
        v,
        BadgeType::Estudante,
        Some(NOW + Duration::days(10)),
    );
    let soon_id = soon.id;
    BadgeRepository::insert(&store, soon).await.unwrap();
    BadgeRepository::insert(
        &store,
        badge(
            owner,
            v,
            BadgeType::Estudante,
            Some(NOW + Duration::days(90)),
        ),
    )
    .await
    .unwrap();
    BadgeRepository::insert(
        &store,
        badge(owner, v, BadgeType::Medico, Some(NOW + Duration::days(10))),
    )
    .await
    .unwrap();
    BadgeRepository::insert(
        &store,
        badge(
            owner,
            v,
            BadgeType::Estudante,
            Some(NOW - Duration::days(2)),
        ),
    )
    .await
    .unwrap();

    let found = store
        .expiring_students(NOW, NOW + Duration::days(30))
        .await
        .unwrap();

    assert_eq!(found.len(), 1);
    assert_eq!(found[0].badge_id, soon_id);
    assert_eq!(found[0].email.as_str(), "ana@exemplo.com");
    assert_eq!(found[0].account, AccountStatus::Ativa);
    assert_eq!(found[0].valid_until, NOW + Duration::days(10));

    store.mark_warned(soon_id).await.unwrap();
    assert!(
        store
            .expiring_students(NOW, NOW + Duration::days(30))
            .await
            .unwrap()
            .is_empty()
    );
}
