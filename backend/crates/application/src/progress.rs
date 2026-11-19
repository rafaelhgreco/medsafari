//! Progresso de estudo: sincronização em lote e registro de tentativa avulsa.

use std::collections::HashSet;
use std::sync::Arc;

use domain::Attempt;

use crate::{AttemptRepository, AuthSettings, Clock, PortError, Principal};

#[derive(Debug, thiserror::Error)]
pub enum ProgressError {
    #[error("terms acceptance is pending")]
    TermsPending,
    #[error("too many attempts in one batch")]
    TooManyAttempts,
    #[error(transparent)]
    Infra(#[from] PortError),
}

pub struct SyncProgress {
    attempts: Arc<dyn AttemptRepository>,
    clock: Arc<dyn Clock>,
    settings: AuthSettings,
}

impl SyncProgress {
    pub fn new(
        attempts: Arc<dyn AttemptRepository>,
        clock: Arc<dyn Clock>,
        settings: AuthSettings,
    ) -> Self {
        Self {
            attempts,
            clock,
            settings,
        }
    }

    /// Grava as tentativas novas e devolve o progresso completo da conta.
    pub async fn execute(
        &self,
        principal: &Principal,
        batch: Vec<Attempt>,
    ) -> Result<Vec<Attempt>, ProgressError> {
        if principal.terms_pending {
            return Err(ProgressError::TermsPending);
        }
        if batch.len() > self.settings.max_attempts_per_batch {
            return Err(ProgressError::TooManyAttempts);
        }
        let mut seen = HashSet::new();
        let unique: Vec<Attempt> = batch
            .into_iter()
            .filter(|attempt| seen.insert(attempt.attempt_id))
            .collect();

        self.attempts
            .insert_many(principal.user_id, &unique, self.clock.now())
            .await?;
        Ok(self.attempts.list(principal.user_id).await?)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordOutcome {
    Created,
    AlreadyExisted,
}

pub struct RecordAttempt {
    attempts: Arc<dyn AttemptRepository>,
    clock: Arc<dyn Clock>,
}

impl RecordAttempt {
    pub fn new(attempts: Arc<dyn AttemptRepository>, clock: Arc<dyn Clock>) -> Self {
        Self { attempts, clock }
    }

    pub async fn execute(
        &self,
        principal: &Principal,
        attempt: Attempt,
    ) -> Result<RecordOutcome, ProgressError> {
        if principal.terms_pending {
            return Err(ProgressError::TermsPending);
        }
        let created = self
            .attempts
            .insert_one(principal.user_id, &attempt, self.clock.now())
            .await?;
        Ok(if created {
            RecordOutcome::Created
        } else {
            RecordOutcome::AlreadyExisted
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::MockAttemptRepository;
    use crate::MockClock;
    use domain::{AttemptId, SessionId, UserId};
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

    fn record(repo: MockAttemptRepository) -> RecordAttempt {
        RecordAttempt::new(Arc::new(repo), clock())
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
}
