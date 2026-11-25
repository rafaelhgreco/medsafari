mod support;

use adapters_postgres::PgStore;
use application::modules::auth::{NewUser, UserRepository};
use application::modules::progress::AttemptRepository;
use domain::modules::auth::{Email, UserId};
use domain::modules::progress::{Attempt, AttemptId};
use support::{TestDb, test_db};
use time::{Duration, OffsetDateTime, macros::datetime};
use uuid::Uuid;

const NOW: OffsetDateTime = datetime!(2026-11-18 12:00:00 UTC);

fn attempt(n: u128, answered_at: OffsetDateTime) -> Attempt {
    Attempt {
        attempt_id: AttemptId(Uuid::from_u128(n)),
        question_id: format!("q-{n}"),
        selected_option: "C".to_string(),
        is_correct: true,
        answered_at,
        device_id: None,
    }
}

async fn store_with_user(raw_email: &str) -> (PgStore, TestDb, UserId) {
    let db = test_db().await;
    let store = PgStore::new(db.pool.clone());
    let id = UserId(Uuid::new_v4());
    store
        .create_with_acceptances(
            NewUser {
                id,
                email: Email::parse(raw_email).unwrap(),
                display_name: None,
                verified_at: NOW,
            },
            vec![],
        )
        .await
        .unwrap();
    (store, db, id)
}

async fn other_user(store: &PgStore, raw_email: &str) -> UserId {
    let id = UserId(Uuid::new_v4());
    store
        .create_with_acceptances(
            NewUser {
                id,
                email: Email::parse(raw_email).unwrap(),
                display_name: None,
                verified_at: NOW,
            },
            vec![],
        )
        .await
        .unwrap();
    id
}

#[tokio::test]
async fn ac_28_br_16_insert_many_skips_existing_attempt_ids() {
    let (store, _db, user) = store_with_user("ana@exemplo.com").await;
    let thirty: Vec<Attempt> = (1..=30).map(|n| attempt(n, NOW)).collect();
    store.insert_many(user, &thirty, NOW).await.unwrap();
    let mixed: Vec<Attempt> = (28..=35).map(|n| attempt(n, NOW)).collect();

    let inserted = store.insert_many(user, &mixed, NOW).await.unwrap();

    assert_eq!(inserted, 5);
    assert_eq!(store.list(user).await.unwrap().len(), 35);
}

#[tokio::test]
async fn ac_29_br_16_repeating_the_batch_inserts_zero() {
    let (store, _db, user) = store_with_user("ana@exemplo.com").await;
    let batch: Vec<Attempt> = (1..=5).map(|n| attempt(n, NOW)).collect();
    store.insert_many(user, &batch, NOW).await.unwrap();

    let again = store.insert_many(user, &batch, NOW).await.unwrap();

    assert_eq!(again, 0);
    assert_eq!(store.list(user).await.unwrap().len(), 5);
}

#[tokio::test]
async fn ac_28_br_16_insert_many_with_empty_slice_inserts_nothing() {
    let (store, _db, user) = store_with_user("ana@exemplo.com").await;

    assert_eq!(store.insert_many(user, &[], NOW).await.unwrap(), 0);
    assert!(store.list(user).await.unwrap().is_empty());
}

#[tokio::test]
async fn ac_30_br_17_list_returns_all_attempts_of_user_only_in_answer_order() {
    let (store, _db, ana) = store_with_user("ana@exemplo.com").await;
    let bia = other_user(&store, "bia@exemplo.com").await;
    store
        .insert_many(
            ana,
            &[
                attempt(2, NOW + Duration::minutes(2)),
                attempt(1, NOW + Duration::minutes(1)),
            ],
            NOW,
        )
        .await
        .unwrap();
    store
        .insert_many(bia, &[attempt(3, NOW)], NOW)
        .await
        .unwrap();

    let ids: Vec<u128> = store
        .list(ana)
        .await
        .unwrap()
        .iter()
        .map(|a| a.attempt_id.0.as_u128())
        .collect();

    assert_eq!(ids, [1, 2]);
}

#[tokio::test]
async fn ac_30_br_17_list_round_trips_every_field() {
    let (store, _db, user) = store_with_user("ana@exemplo.com").await;
    let mut original = attempt(7, NOW);
    original.selected_option = "E".to_string();
    original.is_correct = false;
    original.device_id = Some(Uuid::from_u128(99));
    store
        .insert_many(user, std::slice::from_ref(&original), NOW)
        .await
        .unwrap();

    let listed = store.list(user).await.unwrap();

    assert_eq!(listed, vec![original]);
}

#[tokio::test]
async fn ac_32_br_18_insert_one_reports_duplicate() {
    let (store, _db, user) = store_with_user("ana@exemplo.com").await;
    let one = attempt(1, NOW);

    let first = store.insert_one(user, &one, NOW).await.unwrap();
    let second = store.insert_one(user, &one, NOW).await.unwrap();

    assert!(first);
    assert!(!second);
    assert_eq!(store.list(user).await.unwrap().len(), 1);
}

#[tokio::test]
async fn ac_33_br_19_attempt_with_unknown_question_is_stored() {
    let (store, _db, user) = store_with_user("ana@exemplo.com").await;
    let mut unknown = attempt(1, NOW);
    unknown.question_id = "questao-que-nao-existe".to_string();

    assert!(store.insert_one(user, &unknown, NOW).await.unwrap());
}
