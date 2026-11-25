use super::*;
use domain::modules::auth::AccountStatus;

use crate::modules::progress::MockAttemptRepository;

use crate::shared::MockClock;

use domain::modules::auth::{SessionId, UserId};
use domain::modules::progress::AttemptId;

use time::{OffsetDateTime, macros::datetime};

use uuid::Uuid;

const NOW: OffsetDateTime = datetime!(2026-11-18 12:00:00 UTC);

fn user_id() -> UserId {
    UserId(Uuid::from_u128(1))
}

fn principal(terms_pending: bool) -> Principal {
    Principal {
        user_id: user_id(),
        session_id: SessionId(Uuid::from_u128(2)),
        terms_pending,
        account_status: AccountStatus::Ativa,
        is_staff: false,
    }
}

fn attempt(n: u128) -> Attempt {
    Attempt {
        attempt_id: AttemptId(Uuid::from_u128(n)),
        question_id: format!("q-{n}"),
        selected_option: "C".to_string(),
        is_correct: n.is_multiple_of(2),
        answered_at: NOW,
        device_id: None,
    }
}

fn clock() -> Arc<MockClock> {
    let mut clock = MockClock::new();
    clock.expect_now().returning(|| NOW);
    Arc::new(clock)
}

fn sync(repo: MockAttemptRepository) -> SyncProgress {
    SyncProgress::new(Arc::new(repo), clock(), AuthSettings::default())
}

#[tokio::test]
async fn ac_28_br_16_sync_inserts_new_attempts_and_returns_full_list() {
    let mut repo = MockAttemptRepository::new();
    repo.expect_insert_many()
        .withf(|id, attempts, now| *id == user_id() && attempts.len() == 2 && *now == NOW)
        .times(1)
        .returning(|_, _, _| Ok(2));
    repo.expect_list()
        .times(1)
        .returning(|_| Ok(vec![attempt(1), attempt(2), attempt(3)]));

    let all = sync(repo)
        .execute(&principal(false), vec![attempt(1), attempt(2)])
        .await
        .unwrap();

    assert_eq!(all, vec![attempt(1), attempt(2), attempt(3)]);
}

#[tokio::test]
async fn ac_29_br_16_sync_with_same_attempts_adds_nothing() {
    let mut repo = MockAttemptRepository::new();
    repo.expect_insert_many().returning(|_, _, _| Ok(0));
    repo.expect_list()
        .returning(|_| Ok(vec![attempt(1), attempt(2)]));

    let all = sync(repo)
        .execute(&principal(false), vec![attempt(1), attempt(2)])
        .await
        .unwrap();

    assert_eq!(all.len(), 2);
}

#[tokio::test]
async fn ac_28_br_16_sync_with_empty_list_returns_account_progress() {
    let mut repo = MockAttemptRepository::new();
    repo.expect_insert_many()
        .withf(|_, attempts, _| attempts.is_empty())
        .returning(|_, _, _| Ok(0));
    repo.expect_list().returning(|_| Ok(vec![attempt(1)]));

    let all = sync(repo).execute(&principal(false), vec![]).await.unwrap();

    assert_eq!(all, vec![attempt(1)]);
}

#[tokio::test]
async fn ac_30_br_17_sync_returns_attempts_of_account_not_only_sent() {
    let mut repo = MockAttemptRepository::new();
    repo.expect_insert_many().returning(|_, _, _| Ok(1));
    repo.expect_list()
        .withf(|id| *id == user_id())
        .returning(|_| Ok((1..=31).map(attempt).collect()));

    let all = sync(repo)
        .execute(&principal(false), vec![attempt(31)])
        .await
        .unwrap();

    assert_eq!(all.len(), 31);
}

#[tokio::test]
async fn ac_28_br_16_duplicate_attempt_id_in_one_batch_counts_once() {
    let mut repo = MockAttemptRepository::new();
    repo.expect_insert_many()
        .withf(|_, attempts, _| attempts.len() == 1)
        .times(1)
        .returning(|_, _, _| Ok(1));
    repo.expect_list().returning(|_| Ok(vec![attempt(1)]));

    sync(repo)
        .execute(&principal(false), vec![attempt(1), attempt(1)])
        .await
        .unwrap();
}

#[tokio::test]
async fn ac_26_br_14_sync_refused_when_terms_pending() {
    let result = sync(MockAttemptRepository::new())
        .execute(&principal(true), vec![attempt(1)])
        .await;

    assert!(matches!(result, Err(ProgressError::TermsPending)));
}

#[tokio::test]
async fn ac_28_br_16_batch_over_1000_is_rejected() {
    let batch: Vec<Attempt> = (1..=1001).map(attempt).collect();

    let result = sync(MockAttemptRepository::new())
        .execute(&principal(false), batch)
        .await;

    assert!(matches!(result, Err(ProgressError::TooManyAttempts)));
}

#[tokio::test]
async fn ac_28_br_16_batch_of_exactly_1000_is_accepted() {
    let mut repo = MockAttemptRepository::new();
    repo.expect_insert_many().returning(|_, _, _| Ok(1000));
    repo.expect_list().returning(|_| Ok(vec![]));
    let batch: Vec<Attempt> = (1..=1000).map(attempt).collect();

    let result = sync(repo).execute(&principal(false), batch).await;

    assert!(result.is_ok());
}
