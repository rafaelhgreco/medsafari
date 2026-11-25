use std::sync::Arc;

use uuid::Uuid;

use crate::modules::account::{AccountAppError, DataExportRepository};
use crate::modules::auth::Principal;
use crate::modules::verification::FileStorage;
use crate::shared::Clock;

/// Entrega o arquivo só ao dono, logado, e só dentro da validade do link.
pub struct DownloadDataExport {
    exports: Arc<dyn DataExportRepository>,
    storage: Arc<dyn FileStorage>,
    clock: Arc<dyn Clock>,
}

impl DownloadDataExport {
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

    pub async fn execute(
        &self,
        principal: &Principal,
        id: Uuid,
    ) -> Result<Vec<u8>, AccountAppError> {
        principal.require_active()?;
        let export = self
            .exports
            .find(id)
            .await?
            .filter(|export| export.user_id == principal.user_id)
            .filter(|export| self.clock.now() <= export.expires_at)
            .ok_or(AccountAppError::NotFound)?;
        self.storage
            .get(export.file_key)
            .await?
            .ok_or(AccountAppError::NotFound)
    }
}

#[cfg(test)]
#[path = "__tests__/download_data_export.usecase.test.rs"]
mod tests;
