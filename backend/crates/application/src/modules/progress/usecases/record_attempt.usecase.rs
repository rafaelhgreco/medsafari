//! Progresso de estudo: sincronização em lote e registro de tentativa avulsa.

use std::sync::Arc;

use domain::modules::progress::Attempt;

use crate::modules::auth::Principal;
use crate::modules::progress::AttemptRepository;
use crate::modules::progress::ProgressError;
use crate::shared::Clock;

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
#[path = "__tests__/record_attempt.usecase.test.rs"]
mod tests;
