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

fn record(repo: MockAttemptRepository) -> RecordAttempt {
    RecordAttempt::new(Arc::new(repo), clock())
}

#[tokio::test]
async fn ac_26_br_14_record_refused_when_terms_pending() {
    let result = record(MockAttemptRepository::new())
        .execute(&principal(true), attempt(1))
        .await;

    assert!(matches!(result, Err(ProgressError::TermsPending)));
}

#[tokio::test]
async fn ac_31_br_18_record_creates_attempt() {
    let mut repo = MockAttemptRepository::new();
    repo.expect_insert_one()
        .withf(|id, attempt_in, now| {
            *id == user_id() && attempt_in.attempt_id == attempt(7).attempt_id && *now == NOW
        })
        .times(1)
        .returning(|_, _, _| Ok(true));

    let outcome = record(repo)
        .execute(&principal(false), attempt(7))
        .await
        .unwrap();

    assert_eq!(outcome, RecordOutcome::Created);
}

#[tokio::test]
async fn ac_32_br_18_record_twice_reports_already_existed() {
    let mut repo = MockAttemptRepository::new();
    repo.expect_insert_one().returning(|_, _, _| Ok(false));

    let outcome = record(repo)
        .execute(&principal(false), attempt(7))
        .await
        .unwrap();

    assert_eq!(outcome, RecordOutcome::AlreadyExisted);
}

#[tokio::test]
async fn ac_33_br_19_record_does_not_check_question_existence() {
    let mut repo = MockAttemptRepository::new();
    repo.expect_insert_one().returning(|_, _, _| Ok(true));
    let mut unknown = attempt(8);
    unknown.question_id = "questao-que-nao-existe".to_string();

    let outcome = record(repo).execute(&principal(false), unknown).await;

    assert!(outcome.is_ok());
}
