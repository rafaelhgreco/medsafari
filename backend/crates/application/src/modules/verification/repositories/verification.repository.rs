use async_trait::async_trait;
use domain::modules::auth::UserId;
use domain::modules::profile::{BrazilianUf, CrmNumber};
use domain::modules::verification::{Verification, VerificationItemType};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::shared::PortError;

/// Comprovante guardado junto com o pedido.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewEvidence {
    pub file_key: String,
    /// Data de emissão da declaração (residência).
    pub issued_at: Option<OffsetDateTime>,
}

#[cfg_attr(any(test, feature = "mocks"), mockall::automock)]
#[async_trait]
pub trait VerificationRepository: Send + Sync {
    async fn insert(
        &self,
        verification: &Verification,
        evidence: Option<NewEvidence>,
    ) -> Result<(), PortError>;
    async fn list_for_user(&self, user_id: UserId) -> Result<Vec<Verification>, PortError>;
    /// Pedido pendente do item, se houver.
    async fn find_open(
        &self,
        user_id: UserId,
        item_type: VerificationItemType,
        item_id: Uuid,
    ) -> Result<Option<Verification>, PortError>;
    /// O CRM já está verificado em outra conta?
    async fn crm_verified_elsewhere(
        &self,
        number: CrmNumber,
        uf: BrazilianUf,
        except_user: UserId,
    ) -> Result<bool, PortError>;
    /// Comprovantes de verificações decididas cujo prazo de guarda já passou.
    async fn expired_evidence(&self, now: OffsetDateTime)
    -> Result<Vec<(Uuid, String)>, PortError>;
    /// Esquece a chave do arquivo, mantendo o registro da decisão.
    async fn clear_file(&self, verification_id: Uuid) -> Result<(), PortError>;
}
