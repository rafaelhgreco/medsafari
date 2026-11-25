use async_trait::async_trait;
use domain::modules::auth::UserId;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::shared::PortError;

/// Domínio pedido por usuários cuja universidade ainda não o tem na lista.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DomainRequest {
    pub domain: String,
    pub requests: u64,
    pub last_requested_at: OffsetDateTime,
}

#[cfg_attr(any(test, feature = "mocks"), mockall::automock)]
#[async_trait]
pub trait EmailDomainRepository: Send + Sync {
    async fn university_for_domain(&self, domain: String) -> Result<Option<Uuid>, PortError>;
    /// Pedido de inclusão de um domínio que a equipe ainda não listou.
    /// Domínios pedidos, do mais pedido para o menos pedido.
    async fn recent_requests(&self, limit: u32) -> Result<Vec<DomainRequest>, PortError>;
    async fn record_request(
        &self,
        user_id: UserId,
        domain: String,
        at: OffsetDateTime,
    ) -> Result<(), PortError>;
}
