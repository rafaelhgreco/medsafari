use std::sync::Arc;

use crate::modules::account::{AccountAppError, DataExportRepository};
use crate::modules::verification::FileStorage;
use crate::shared::Clock;

/// Rotina: apaga as exportações cujo link já venceu.
pub struct PurgeExpiredExports {
    exports: Arc<dyn DataExportRepository>,
    storage: Arc<dyn FileStorage>,
    clock: Arc<dyn Clock>,
}

impl PurgeExpiredExports {
    pub fn new(
        exports: Arc<dyn DataExportRepository>,
        storage: Arc<dyn FileStorage>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            exports,
            storage,
            clock,
        }
    }

    pub async fn execute(&self) -> Result<u64, AccountAppError> {
        let expired = self.exports.expired(self.clock.now()).await?;
        for (id, key) in &expired {
            self.storage.delete(key.clone()).await?;
            self.exports.delete(*id).await?;
        }
        Ok(expired.len() as u64)
    }
}

#[cfg(test)]
#[path = "__tests__/purge_expired_exports.usecase.test.rs"]
mod tests;
