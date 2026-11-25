//! Progresso de estudo: sincronização em lote e registro de tentativa avulsa.

use std::collections::HashSet;
use std::sync::Arc;

use domain::modules::progress::Attempt;

use crate::AuthSettings;
use crate::modules::auth::Principal;
use crate::modules::progress::AttemptRepository;
use crate::shared::{Clock, PortError};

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

#[cfg(test)]
#[path = "__tests__/sync_progress.usecase.test.rs"]
mod tests;
