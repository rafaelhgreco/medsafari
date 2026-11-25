use async_trait::async_trait;
use domain::modules::auth::UserId;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::shared::PortError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewExport {
    pub id: Uuid,
    pub user_id: UserId,
    pub file_key: String,
    pub requested_at: OffsetDateTime,
    pub expires_at: OffsetDateTime,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredExport {
    pub id: Uuid,
    pub user_id: UserId,
    pub file_key: String,
    pub expires_at: OffsetDateTime,
}

#[cfg_attr(any(test, feature = "mocks"), mockall::automock)]
#[async_trait]
pub trait DataExportRepository: Send + Sync {
    async fn last_requested_at(&self, user_id: UserId)
    -> Result<Option<OffsetDateTime>, PortError>;
    /// Monta o documento JSON com os dados da conta, sem os comprovantes.
    async fn build_document(
        &self,
        user_id: UserId,
        generated_at: OffsetDateTime,
    ) -> Result<Vec<u8>, PortError>;
    async fn insert(&self, export: &NewExport) -> Result<(), PortError>;
    async fn find(&self, id: Uuid) -> Result<Option<StoredExport>, PortError>;
    async fn expired(&self, now: OffsetDateTime) -> Result<Vec<(Uuid, String)>, PortError>;
    async fn delete(&self, id: Uuid) -> Result<(), PortError>;
}
