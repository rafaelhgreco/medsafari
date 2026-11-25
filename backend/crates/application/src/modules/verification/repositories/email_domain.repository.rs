use async_trait::async_trait;
use domain::modules::auth::UserId;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::shared::PortError;

#[cfg_attr(any(test, feature = "mocks"), mockall::automock)]
#[async_trait]
pub trait EmailDomainRepository: Send + Sync {
    async fn university_for_domain(&self, domain: String) -> Result<Option<Uuid>, PortError>;
    /// Pedido de inclusão de um domínio que a equipe ainda não listou.
    async fn record_request(
        &self,
        user_id: UserId,
        domain: String,
        at: OffsetDateTime,
    ) -> Result<(), PortError>;
}
