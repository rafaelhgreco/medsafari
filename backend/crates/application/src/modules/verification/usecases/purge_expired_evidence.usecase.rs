use std::sync::Arc;

use crate::modules::verification::{FileStorage, VerificationAppError, VerificationRepository};
use crate::shared::Clock;

/// Rotina: apaga os comprovantes depois do prazo de guarda e mantém o registro da decisão.
pub struct PurgeExpiredEvidence {
    verifications: Arc<dyn VerificationRepository>,
    storage: Arc<dyn FileStorage>,
    clock: Arc<dyn Clock>,
}

impl PurgeExpiredEvidence {
    pub fn new(
        verifications: Arc<dyn VerificationRepository>,
        storage: Arc<dyn FileStorage>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            verifications,
            storage,
            clock,
        }
    }

    pub async fn execute(&self) -> Result<u64, VerificationAppError> {
        let expired = self
            .verifications
            .expired_evidence(self.clock.now())
            .await?;
        for (verification_id, file_key) in &expired {
            self.storage.delete(file_key.clone()).await?;
            self.verifications.clear_file(*verification_id).await?;
        }
        Ok(expired.len() as u64)
    }
}

#[cfg(test)]
#[path = "__tests__/purge_expired_evidence.usecase.test.rs"]
mod tests;
