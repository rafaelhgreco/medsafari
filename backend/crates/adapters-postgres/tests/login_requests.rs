mod support;

use adapters_postgres::PgStore;
use application::modules::auth::{
    CodeOutcome, ConsumeOutcome, LoginRequestRepository, NewLoginRequest, PendingSignupRepository,
};
use domain::modules::auth::Email;
use support::test_db;
use time::{Duration, OffsetDateTime, macros::datetime};
use uuid::Uuid;

const NOW: OffsetDateTime = datetime!(2026-11-18 12:00:00 UTC);

fn email(raw: &str) -> Email {
    Email::parse(raw).unwrap()
}

fn request(
    raw_email: &str,
    token: &str,
    code: &str,
    created_at: OffsetDateTime,
) -> NewLoginRequest {
    NewLoginRequest {
        id: Uuid::new_v4(),
        email: email(raw_email),
        token_hash: format!("h:{token}"),
        code_hash: format!("h:{code}"),
        ip: "1.2.3.4".to_string(),
        created_at,
        expires_at: created_at + Duration::minutes(15),
    }
}

async fn insert_request(
    store: &PgStore,
    request: NewLoginRequest,
) -> Result<(), application::shared::PortError> {
    LoginRequestRepository::insert(store, request).await
}

async fn store() -> (PgStore, support::TestDb) {
    let db = test_db().await;
    (PgStore::new(db.pool.clone()), db)
}

async fn code_attempts_in_db(db: &support::TestDb, token: &str) -> i32 {
    sqlx::query_scalar("SELECT code_attempts FROM login_requests WHERE token_hash = $1")
        .bind(format!("h:{token}"))
        .fetch_one(&db.pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn ac_10_br_06_token_consumed_once_even_in_parallel() {
    let (store, _db) = store().await;
    insert_request(&store, request("ana@exemplo.com", "tok", "123456", NOW))
        .await
        .unwrap();

    let attempts = (0..8).map(|_| {
        let store = store.clone();
        tokio::spawn(async move { store.consume_by_token("h:tok", NOW).await.unwrap() })
    });
    let mut consumed = 0;
    for handle in attempts {
        if matches!(handle.await.unwrap(), ConsumeOutcome::Consumed(_)) {
            consumed += 1;
        }
    }

    assert_eq!(consumed, 1);
}

#[tokio::test]
async fn ac_10_br_06_consume_returns_the_requested_email() {
    let (store, _db) = store().await;
    insert_request(&store, request("ana@exemplo.com", "tok", "123456", NOW))
        .await
        .unwrap();

    let outcome = store.consume_by_token("h:tok", NOW).await.unwrap();

    assert_eq!(outcome, ConsumeOutcome::Consumed(email("ana@exemplo.com")));
    assert_eq!(
        store.consume_by_token("h:tok", NOW).await.unwrap(),
        ConsumeOutcome::Gone
    );
}

#[tokio::test]
async fn ac_11_br_06_request_expires_at_the_boundary() {
    let (store, _db) = store().await;
    insert_request(&store, request("ana@exemplo.com", "a", "111111", NOW))
        .await
        .unwrap();
    insert_request(&store, request("bia@exemplo.com", "b", "222222", NOW))
        .await
        .unwrap();
    let expiry = NOW + Duration::minutes(15);

    let at_expiry = store.consume_by_token("h:a", expiry).await.unwrap();
    let before = store
        .consume_by_token("h:b", expiry - Duration::seconds(1))
        .await
        .unwrap();

    assert_eq!(at_expiry, ConsumeOutcome::Gone);
    assert!(matches!(before, ConsumeOutcome::Consumed(_)));
}

#[tokio::test]
async fn ac_10_br_06_using_the_link_invalidates_the_code() {
    let (store, _db) = store().await;
    insert_request(&store, request("ana@exemplo.com", "tok", "123456", NOW))
        .await
        .unwrap();
    store.consume_by_token("h:tok", NOW).await.unwrap();

    let outcome = store
        .verify_code(&email("ana@exemplo.com"), "h:123456", NOW, 5)
        .await
        .unwrap();

    assert_eq!(outcome, CodeOutcome::Gone);
}

#[tokio::test]
async fn ac_10_br_06_using_the_code_invalidates_the_link() {
    let (store, _db) = store().await;
    insert_request(&store, request("ana@exemplo.com", "tok", "123456", NOW))
        .await
        .unwrap();

    let code = store
        .verify_code(&email("ana@exemplo.com"), "h:123456", NOW, 5)
        .await
        .unwrap();
    let link = store.consume_by_token("h:tok", NOW).await.unwrap();

    assert_eq!(code, CodeOutcome::Consumed);
    assert_eq!(link, ConsumeOutcome::Gone);
}

#[tokio::test]
async fn ac_12_br_07_wrong_codes_report_decreasing_remaining_attempts() {
    let (store, _db) = store().await;
    insert_request(&store, request("ana@exemplo.com", "tok", "123456", NOW))
        .await
        .unwrap();
    let ana = email("ana@exemplo.com");

    let mut remaining = Vec::new();
    for _ in 0..5 {
        match store.verify_code(&ana, "h:000000", NOW, 5).await.unwrap() {
            CodeOutcome::Wrong { remaining: left } => remaining.push(left),
            other => panic!("unexpected outcome: {other:?}"),
        }
    }

    assert_eq!(remaining, [4, 3, 2, 1, 0]);
}

#[tokio::test]
async fn ac_12_br_07_correct_code_after_five_wrong_is_gone() {
    let (store, _db) = store().await;
    insert_request(&store, request("ana@exemplo.com", "tok", "123456", NOW))
        .await
        .unwrap();
    let ana = email("ana@exemplo.com");
    for _ in 0..5 {
        store.verify_code(&ana, "h:000000", NOW, 5).await.unwrap();
    }

    let code = store.verify_code(&ana, "h:123456", NOW, 5).await.unwrap();
    let link = store.consume_by_token("h:tok", NOW).await.unwrap();

    assert_eq!(code, CodeOutcome::Gone);
    assert_eq!(link, ConsumeOutcome::Gone);
}

#[tokio::test]
async fn ac_12_br_07_parallel_wrong_codes_never_exceed_five_attempts() {
    let (store, db) = store().await;
    insert_request(&store, request("ana@exemplo.com", "tok", "123456", NOW))
        .await
        .unwrap();

    let attempts = (0..12).map(|_| {
        let store = store.clone();
        tokio::spawn(async move {
            store
                .verify_code(&email("ana@exemplo.com"), "h:000000", NOW, 5)
                .await
                .unwrap()
        })
    });
    let (mut wrong, mut gone) = (0, 0);
    for handle in attempts {
        match handle.await.unwrap() {
            CodeOutcome::Wrong { .. } => wrong += 1,
            CodeOutcome::Gone => gone += 1,
            CodeOutcome::Consumed => panic!("wrong code must never be accepted"),
        }
    }

    assert_eq!(wrong, 5);
    assert_eq!(gone, 7);
    assert_eq!(code_attempts_in_db(&db, "tok").await, 5);
}

#[tokio::test]
async fn ac_12_br_07_verify_code_uses_only_the_latest_open_request() {
    let (store, _db) = store().await;
    let ana = email("ana@exemplo.com");
    insert_request(&store, request("ana@exemplo.com", "old", "111111", NOW))
        .await
        .unwrap();
    store.invalidate_open(&ana, NOW).await.unwrap();
    insert_request(
        &store,
        request(
            "ana@exemplo.com",
            "new",
            "222222",
            NOW + Duration::minutes(1),
        ),
    )
    .await
    .unwrap();
    let now = NOW + Duration::minutes(2);

    let old = store.verify_code(&ana, "h:111111", now, 5).await.unwrap();
    let new = store.verify_code(&ana, "h:222222", now, 5).await.unwrap();

    assert!(matches!(old, CodeOutcome::Wrong { .. }));
    assert_eq!(new, CodeOutcome::Consumed);
}

#[tokio::test]
async fn ac_05_br_08_new_request_invalidates_open_ones_of_same_email() {
    let (store, _db) = store().await;
    insert_request(&store, request("ana@exemplo.com", "a1", "111111", NOW))
        .await
        .unwrap();
    insert_request(&store, request("ana@exemplo.com", "a2", "222222", NOW))
        .await
        .unwrap();
    insert_request(&store, request("bia@exemplo.com", "b1", "333333", NOW))
        .await
        .unwrap();

    store
        .invalidate_open(&email("ana@exemplo.com"), NOW)
        .await
        .unwrap();

    assert_eq!(
        store.consume_by_token("h:a1", NOW).await.unwrap(),
        ConsumeOutcome::Gone
    );
    assert_eq!(
        store.consume_by_token("h:a2", NOW).await.unwrap(),
        ConsumeOutcome::Gone
    );
    assert!(matches!(
        store.consume_by_token("h:b1", NOW).await.unwrap(),
        ConsumeOutcome::Consumed(_)
    ));
}

#[tokio::test]
async fn ac_06_br_09_counts_by_email_window_ignore_older_rows() {
    let (store, _db) = store().await;
    let ana = email("ana@exemplo.com");
    for (i, age) in [1, 5, 14, 16, 120].into_iter().enumerate() {
        let created = NOW - Duration::minutes(age);
        insert_request(
            &store,
            request("ana@exemplo.com", &format!("t{i}"), "111111", created),
        )
        .await
        .unwrap();
    }
    insert_request(&store, request("bia@exemplo.com", "other", "111111", NOW))
        .await
        .unwrap();

    let last_15 = store
        .count_by_email_since(&ana, NOW - Duration::minutes(15))
        .await
        .unwrap();
    let last_day = store
        .count_by_email_since(&ana, NOW - Duration::days(1))
        .await
        .unwrap();

    assert_eq!(last_15, 3);
    assert_eq!(last_day, 5);
}

#[tokio::test]
async fn ac_07_br_09_counts_by_ip_in_last_hour() {
    let (store, _db) = store().await;
    for (i, age) in [1, 30, 61].into_iter().enumerate() {
        insert_request(
            &store,
            request(
                "ana@exemplo.com",
                &format!("t{i}"),
                "111111",
                NOW - Duration::minutes(age),
            ),
        )
        .await
        .unwrap();
    }

    let from_ip = store
        .count_by_ip_since("1.2.3.4", NOW - Duration::hours(1))
        .await
        .unwrap();
    let from_other = store
        .count_by_ip_since("9.9.9.9", NOW - Duration::hours(1))
        .await
        .unwrap();

    assert_eq!(from_ip, 2);
    assert_eq!(from_other, 0);
}

#[tokio::test]
async fn ac_14_br_09_code_attempts_by_ip_are_counted() {
    let (store, _db) = store().await;
    store
        .log_code_attempt("1.2.3.4", NOW - Duration::minutes(10))
        .await
        .unwrap();
    store
        .log_code_attempt("1.2.3.4", NOW - Duration::minutes(70))
        .await
        .unwrap();
    store.log_code_attempt("9.9.9.9", NOW).await.unwrap();

    let count = store
        .count_code_attempts_by_ip_since("1.2.3.4", NOW - Duration::hours(1))
        .await
        .unwrap();

    assert_eq!(count, 1);
}

#[tokio::test]
async fn ac_18_br_22_pending_signup_is_single_use_and_expires() {
    let (store, _db) = store().await;
    let ana = email("ana@exemplo.com");
    let expires = NOW + Duration::minutes(15);
    PendingSignupRepository::insert(&store, &ana, "h:s1", expires)
        .await
        .unwrap();
    PendingSignupRepository::insert(&store, &ana, "h:s2", expires)
        .await
        .unwrap();

    let first = store.consume("h:s1", NOW).await.unwrap();
    let again = store.consume("h:s1", NOW).await.unwrap();
    let at_expiry = store.consume("h:s2", expires).await.unwrap();

    assert_eq!(first, Some(ana));
    assert_eq!(again, None);
    assert_eq!(at_expiry, None);
}
